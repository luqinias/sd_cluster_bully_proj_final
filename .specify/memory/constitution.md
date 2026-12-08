# Constituição do Projeto — Cluster Rust com Eleição Bully (FEELT37802)

Projeto do Trabalho Final de Sistemas Distribuídos (UFU/FEELT, 2026-2, Prof. Renato Carrijo).
Abordagem escolhida pela equipe: **B — Eleição Bully**.

## Core Principles

### I. Fidelidade ao enunciado (NÃO NEGOCIÁVEL)

- Cada item do enunciado `sd_trabalho_final_cluster_lamport_bully.pdf` é requisito rastreável:
  as 8 etapas da seção 5, os entregáveis da seção 6, os critérios da seção 7 e a lista de
  verificação da seção 10.
- Todo requisito MUST ter um artefato correspondente (arquivo, script, seção do relatório ou
  evidência) listado numa matriz de rastreabilidade.
- Rotas mínimas MUST existir exatamente como pedidas: `GET /health` (200) e `GET /estado` (JSON
  com o líder conhecido e se há eleição em curso), na porta interna 8080.

Justificativa: a nota é atribuída por completude, correção conceitual, evidência e
reprodutibilidade; qualquer item ausente é ponto perdido.

### II. Rust puro, algoritmo próprio, nó = contêiner

- Os nós MUST ser escritos somente em Rust; dependências permitidas: axum, tokio, serde,
  serde_json e um cliente HTTP (reqwest).
- O algoritmo Bully MUST ser implementado pela equipe; é proibida qualquer biblioteca que
  implemente eleição de líder ou consenso.
- Cada nó MUST ser um processo em seu próprio contêiner (nunca uma thread de um mesmo programa).
- Nós MUST se comunicar apenas por mensagens HTTP na rede interna, usando o nome do serviço
  (`rust-1`, `rust-2`, ...). Não há memória nem arquivos compartilhados entre nós.
- O estado interno de cada nó MUST ser protegido contra acesso simultâneo (Mutex), e essa
  proteção MUST ser documentada.

### III. Arquitetura obrigatória

- Nginx `nginx:1.27-alpine` é a única porta publicada no host; balanceia em round-robin as
  rotas gerais e expõe uma rota por nó (`/no/1/`, `/no/2/`, `/no/3/`, ...).
- No mínimo três nós Rust da mesma imagem, configurados por `NODE_ID` e `PEERS`; tempos do
  algoritmo (batimento, tempo-limite, espera do Ok) MUST vir de variáveis de ambiente.
- Docker Compose com rede própria, health check em cada serviço, `depends_on` com
  `condition: service_healthy`, imagens com versão fixa (nunca `latest`).
- Imagem do nó construída em duas etapas (compilar e executar), executando com usuário sem
  privilégios.

### IV. Reprodutibilidade

- O professor MUST conseguir subir, testar, derrubar um nó, recuperar e limpar tudo apenas com
  os comandos do README.
- Scripts MUST ser idempotentes, executáveis a partir de qualquer diretório e falhar com
  mensagem clara quando um pré-requisito estiver ausente.
- Recursos opcionais do ambiente (por exemplo, `tc netem`) MUST ter alternativa documentada
  quando indisponíveis.

### V. Evidência acima de afirmação

- Toda afirmação do relatório MUST apontar para um arquivo em `evidencias/` gerado por script.
- Cada experimento MUST registrar a previsão no formato "Se [evento], então [efeito], porque
  [mecanismo]" antes da execução, e a comparação com o observado depois.
- Logs dos nós MUST ser estruturados (uma linha JSON por evento) para permitir montar a linha
  do tempo das eleições: quem perguntou, quem respondeu, quem venceu.

## Segurança de laboratório

- Sem carga agressiva: geração de tráfego limitada a poucas requisições por segundo.
- Sem portas administrativas expostas: rotas `/interno/*` não são roteadas pelo Nginx; apenas a
  porta do Nginx é publicada (em 127.0.0.1 por padrão).
- Sem senhas, tokens ou segredos no repositório.
- Nenhum comando destrutivo fora da pasta do projeto; a limpeza remove apenas recursos do projeto
  Compose `bully`.

## Honestidade conceitual e fluxo de trabalho

- A documentação MUST declarar o que o Bully não garante: rede confiável assumida, possibilidade
  de dois líderes sob partição (split-brain), tempo-limite como suspeita e não certeza (FLP), e a
  escolha entre consistência e disponibilidade sob partição (CAP).
- Metodologia: Spec Kit (constituição → especificação → plano → tarefas → implementação), com
  artefatos versionados em `specs/`.
- Idioma de toda a documentação: português do Brasil.
- Uso de agentes de IA MUST ser declarado de forma resumida no README e no relatório.

## Governance

- Esta constituição prevalece sobre outras práticas do projeto; conflitos com o enunciado são
  resolvidos a favor do enunciado.
- Emendas exigem registro neste arquivo, com incremento de versão semântico (MAJOR: remoção ou
  redefinição de princípio; MINOR: princípio ou seção nova; PATCH: redação).
- Antes da entrega, a lista de verificação da seção 10 do enunciado e a matriz de
  rastreabilidade MUST ser revisadas contra o repositório.

**Version**: 1.0.0 | **Ratified**: 2026-12-08 | **Last Amended**: 2026-12-08
