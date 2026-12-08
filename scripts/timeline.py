#!/usr/bin/env python3
"""timeline.py - monta a linha do tempo das eleicoes Bully a partir dos logs JSON dos nos.

Uso:
    python3 scripts/timeline.py <logs.jsonl> [--titulo "texto"] [--lider-inicial N]
    python3 scripts/timeline.py <logs.jsonl> --convergencia <t_ms> <lider> [ate_ms]
        imprime quantos ms apos t_ms o ULTIMO no passou a apontar <lider> (medido nos logs)

Entrada: uma linha JSON por evento, emitida por cada no (docker compose logs --no-log-prefix).
Saida (Markdown, no stdout):
  1. blocos de lideranca (quem foi lider, desde quando);
  2. resumo de cada eleicao: quem perguntou, a quem, quem respondeu Ok, quem nao respondeu,
     quem venceu e quanto tempo levou;
  3. todos os eventos do protocolo em ordem de tempo (desempate pelo numero do no).

Os horarios sao comparaveis entre nos porque todos os conteineres usam o relogio do mesmo
host. Em maquinas diferentes seria preciso um relogio logico (Lamport) ou NTP: ver relatorio.
So usa a biblioteca padrao.
"""
import argparse
import json
import sys
from collections import OrderedDict

ROTULOS = {
    "inicio": "processo iniciou",
    "encerramento": "processo recebeu sinal de parada",
    "suspeita": "suspeita de falha do lider (silencio)",
    "eleicao_inicio": "abre eleicao",
    "eleicao_enviada": "envia Eleicao",
    "eleicao_recebida": "recebe Eleicao",
    "eleicao_ignorada": "ignora Eleicao",
    "ok_enviado": "responde Ok",
    "ok_recebido": "recebe Ok",
    "sem_resposta": "sem resposta",
    "aguarda_coordenador": "desiste e aguarda Coordenador",
    "reinicio_eleicao": "reinicia eleicao",
    "vitoria": "VENCE: declara-se lider",
    "coordenador_enviado": "envia Coordenador",
    "coordenador_nao_entregue": "Coordenador nao entregue",
    "coordenador_recebido": "recebe Coordenador",
    "lider_adotado": "passa a apontar o lider",
    "contestacao": "contesta lider menor",
}


def carregar(caminho):
    eventos = []
    with open(caminho, encoding="utf-8") as f:
        for linha in f:
            linha = linha.strip()
            if not linha.startswith("{"):
                continue
            try:
                ev = json.loads(linha)
            except json.JSONDecodeError:
                continue
            if "ts_ms" in ev and "evento" in ev:
                eventos.append(ev)
    # Ordem: carimbo em microssegundos (relogio do mesmo host); empate -> ordem de chegada no log
    # (que preserva a ordem local de cada no).
    for i, ev in enumerate(eventos):
        ev["_ord"] = (ev.get("ts_us", ev["ts_ms"] * 1000), i)
    eventos.sort(key=lambda e: e["_ord"])
    return eventos


def hora(ev):
    return ev["ts"][11:23]  # HH:MM:SS.mmm


def descrever(ev):
    rot = ROTULOS.get(ev["evento"], ev["evento"])
    partes = [rot]
    if ev.get("para") is not None:
        partes.append(f"-> no {ev['para']}")
    if ev.get("de") is not None:
        partes.append(f"(de/sobre no {ev['de']})")
    if ev.get("detalhe"):
        partes.append(f"[{ev['detalhe']}]")
    return " ".join(partes)


def resumo_eleicoes(eventos):
    eleicoes = OrderedDict()
    for ev in eventos:
        eid = ev.get("eleicao")
        tipo = ev["evento"]
        if tipo == "eleicao_inicio" and eid:
            eleicoes[eid] = {
                "id": eid, "dono": ev["no"], "inicio": ev, "motivo": ev.get("detalhe", ""),
                "perguntou": [], "oks": [], "sem": [], "fim": None, "desfecho": "em aberto",
            }
            continue
        if not eid or eid not in eleicoes:
            continue
        e = eleicoes[eid]
        if ev["no"] == e["dono"]:
            if tipo == "eleicao_enviada":
                e["perguntou"].append(ev["para"])
            elif tipo == "ok_recebido":
                e["oks"].append(ev["de"])
            elif tipo == "sem_resposta":
                e["sem"].append(f"{ev['de']} ({ev.get('detalhe', '')})")
            elif tipo == "vitoria":
                e["fim"], e["desfecho"] = ev, f"**no {ev['no']} venceu** ({ev.get('detalhe', '')})"
            elif tipo == "lider_adotado" and e["fim"] is None:
                e["fim"], e["desfecho"] = ev, f"encerrada ao reconhecer o lider {ev['de']}"
            elif tipo == "reinicio_eleicao" and e["fim"] is None:
                e["fim"], e["desfecho"] = ev, "reiniciada (Coordenador nao chegou)"
    return list(eleicoes.values())


def blocos_lideranca(eventos):
    """Cada vitoria abre um bloco; o bloco mostra quando cada no passou a apontar aquele lider."""
    blocos = []
    for ev in eventos:
        if ev["evento"] == "vitoria":
            if blocos and blocos[-1]["lider"] == ev["no"] and not blocos[-1]["fechado"]:
                continue  # reafirmacao do mesmo lider (contestacao), nao e troca
            for b in blocos:
                b["fechado"] = True
            blocos.append({"lider": ev["no"], "desde": ev, "adesoes": OrderedDict(), "fechado": False})
        elif ev["evento"] == "lider_adotado":
            if not blocos or blocos[-1]["lider"] != ev.get("de"):
                # troca de lider sem vitoria na janela (ex.: readocao via Batimento atrasado)
                for b in blocos:
                    b["fechado"] = True
                blocos.append({"lider": ev.get("de"), "desde": ev, "adesoes": OrderedDict(),
                               "fechado": False, "readocao": True})
            b = blocos[-1]
            if ev.get("de") == b["lider"] and ev["no"] not in b["adesoes"]:
                b["adesoes"][ev["no"]] = ev
        elif ev["evento"] == "encerramento":
            for b in blocos:
                if b["lider"] == ev["no"]:
                    b["fechado"] = True
    return blocos


def convergencia(eventos, t_ms, lider):
    """ms entre t_ms e o instante em que o ultimo no passou (e ficou) a apontar `lider`."""
    pior = 0
    for no in sorted({e["no"] for e in eventos}):
        evs = [e for e in eventos if e["no"] == no]
        antes = [e for e in evs if e["ts_ms"] < t_ms]
        depois = [e for e in evs if e["ts_ms"] >= t_ms]
        if not depois:
            continue  # nada mudou neste no depois de t_ms
        ult_dif = max((i for i, e in enumerate(depois) if e.get("lider") != lider), default=None)
        if ult_dif is None:
            if antes and antes[-1].get("lider") == lider:
                continue  # ja apontava o lider e nunca deixou de apontar
            quando = depois[0]["ts_ms"]
        elif ult_dif + 1 < len(depois):
            quando = depois[ult_dif + 1]["ts_ms"]
        else:
            return -1  # este no terminou a janela sem apontar o lider
        pior = max(pior, quando - t_ms)
    return pior


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("arquivo")
    ap.add_argument("--titulo", default="Linha do tempo das eleicoes")
    ap.add_argument("--lider-inicial", type=int, default=None,
                    help="lider ja em exercicio no inicio da janela de logs (bloco 0)")
    ap.add_argument("--convergencia", nargs="+", type=int, metavar="T_MS LIDER [ATE_MS]")
    args = ap.parse_args()
    eventos = carregar(args.arquivo)
    if args.convergencia:
        t_ms, lider = args.convergencia[0], args.convergencia[1]
        if len(args.convergencia) > 2:
            eventos = [e for e in eventos if e["ts_ms"] < args.convergencia[2]]
        print(convergencia(eventos, t_ms, lider))
        return
    out = sys.stdout.write
    out(f"# {args.titulo}\n\n")
    if not eventos:
        out("_Nenhum evento encontrado._\n")
        return
    t0 = eventos[0]["ts_ms"]
    rel = lambda ev: f"+{(ev['ts_ms'] - t0) / 1000:.3f}s"  # noqa: E731
    out(f"Fonte: `{args.arquivo}` ({len(eventos)} eventos). Tempos relativos a {eventos[0]['ts']}.\n\n")

    out("## 1. Blocos de lideranca\n\n")
    out("| # | Lider | Declarou-se em | Nos que passaram a apontar o lider (tempo) |\n|---|---|---|---|\n")
    if args.lider_inicial is not None:
        out(f"| 0 | **no {args.lider_inicial}** | antes da janela (lider inicial, todos o apontavam) | todos |\n")
    for i, b in enumerate(blocos_lideranca(eventos), 1):
        ades = ", ".join(f"no {n} ({rel(e)})" for n, e in b["adesoes"].items()) or "-"
        quando = f"{hora(b['desde'])} ({rel(b['desde'])})"
        if b.get("readocao"):
            quando += " - readotado (sem nova eleicao)"
        out(f"| {i} | **no {b['lider']}** | {quando} | {ades} |\n")

    out("\n## 2. Eleicoes (quem perguntou, quem respondeu, quem venceu)\n\n")
    out("| Eleicao | Aberta por | Inicio | Motivo | Perguntou a | Ok de | Sem resposta | Desfecho | Duracao |\n")
    out("|---|---|---|---|---|---|---|---|---|\n")
    for e in resumo_eleicoes(eventos):
        dur = f"{(e['fim']['ts_ms'] - e['inicio']['ts_ms'])} ms" if e["fim"] else "-"
        motivo = e["motivo"].split(";")[0].replace("motivo=", "")
        out(
            f"| {e['id']} | no {e['dono']} | {hora(e['inicio'])} ({rel(e['inicio'])}) | {motivo} | "
            f"{', '.join(map(str, e['perguntou'])) or '(ninguem: e o maior)'} | "
            f"{', '.join(map(str, e['oks'])) or '-'} | {'; '.join(e['sem']) or '-'} | "
            f"{e['desfecho']} | {dur} |\n"
        )

    out("\n## 3. Eventos em ordem de tempo\n\n```text\n")
    for ev in eventos:
        eid = f" [{ev['eleicao']}]" if ev.get("eleicao") else ""
        lider = ev.get("lider")
        out(f"{hora(ev)} {rel(ev):>9}  no {ev['no']}  lider={lider if lider is not None else '-':<2} {descrever(ev)}{eid}\n")
    out("```\n")


if __name__ == "__main__":
    main()
