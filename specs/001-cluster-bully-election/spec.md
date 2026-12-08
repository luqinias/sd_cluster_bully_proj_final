# Feature Specification: Cluster com Eleição de Líder Bully

**Feature Branch**: `001-cluster-bully-election`

**Created**: 2026-12-08

**Status**: Draft

**Input**: User description: "Cluster de nós Rust em contêineres implementando a Eleição Bully, atrás de um Nginx, conforme o Trabalho Final de SD (abordagem B). Os nós (>=3, NODE_ID e PEERS por env) mantêm sempre um líder vivo e conhecido por todos [...] Entregas: demo.sh, evidências, três experimentos de falha, README, relatório PDF com 8 etapas e referências ABNT, declaração de uso de IA."

> Observação: o enunciado do professor fixa parte da tecnologia (nós em Rust, Nginx 1.27,
> Docker Compose). Essas restrições são tratadas como **restrições do cliente**, registradas na
> constituição, e não como decisões de implementação desta especificação.

## User Scenarios & Testing *(mandatory)*

Atores: **Professor/avaliador** (sobe, testa e derruba o cluster pelo README), **Equipe**
(executa demonstração e experimentos, produz relatório) e **Nós do cluster** (participam da
eleição).

### User Story 1 - Cluster sobe e elege um líder conhecido por todos (Priority: P1)

O avaliador executa um único comando do README; todos os componentes ficam saudáveis e, em
poucos segundos, todos os nós apontam o mesmo líder: o de maior número.

**Why this priority**: sem cluster saudável e líder único, nenhuma outra etapa é avaliável.

**Independent Test**: subir o cluster e consultar o estado de cada nó pela entrada única.

**Acceptance Scenarios**:

1. **Given** o cluster desligado, **When** o avaliador executa o comando de subir, **Then** todos os
   contêineres aparecem como saudáveis e a entrada responde.
2. **Given** o cluster no ar, **When** o estado de cada nó é consultado pela rota específica do nó,
   **Then** todos informam o mesmo líder (o maior número) e nenhuma eleição em curso.
3. **Given** o cluster no ar, **When** o estado é consultado repetidamente pela rota geral,
   **Then** as respostas alternam entre os nós (round-robin).

---

### User Story 2 - Líder cai, novo líder é eleito e o antigo retoma ao voltar (Priority: P1)

A equipe derruba o líder; os nós restantes percebem a ausência de batimentos, fazem a eleição
Bully e passam a apontar o maior nó vivo. Quando o antigo líder volta, ele retoma a liderança.

**Why this priority**: é o comportamento central do algoritmo exigido (Etapas 4 e 5).

**Independent Test**: executar o script de demonstração, que registra os três blocos (líder
inicial, novo líder, líder antigo de volta) em arquivos de evidência.

**Acceptance Scenarios**:

1. **Given** líder N ativo, **When** N é parado, **Then** dentro do prazo previsto todos os nós
   vivos apontam N−1 como líder.
2. **Given** N−1 como líder e N parado, **When** N é religado, **Then** N inicia eleição, não recebe
   Ok de ninguém maior, anuncia-se Coordenador e todos passam a apontar N.
3. **Given** uma eleição ocorrida, **When** a linha do tempo é gerada, **Then** ela mostra, em
   ordem temporal, quem perguntou, quem respondeu Ok e quem venceu.

---

### User Story 3 - Experimentos de falha com previsão e evidência (Priority: P2)

A equipe roda três experimentos (derrubar o líder; derrubar o líder e o segundo maior ao mesmo
tempo; isolar ou atrasar um nó), cada um com previsão escrita antes, medição de tempo de
convergência e conclusão.

**Why this priority**: Etapa 6 (4,5 pontos) e base da análise da Etapa 7.

**Independent Test**: cada experimento é um comando que gera um arquivo próprio em
`evidencias/` com previsão, eventos observados, tempo medido e veredito.

**Acceptance Scenarios**:

1. **Given** o cluster estável, **When** o experimento 1 roda, **Then** o arquivo de evidência
   registra o tempo até o novo líder e compara com a previsão.
2. **Given** o cluster estável, **When** o líder e o segundo maior caem juntos, **Then** o terceiro
   maior assume e a evidência mostra Eleições sem resposta aos dois nós caídos.
3. **Given** o cluster estável, **When** um nó é isolado da rede (ou atrasado), **Then** a evidência
   mostra se houve dois líderes simultâneos e por quanto tempo, e o reagrupamento após a cura.

---

### User Story 4 - Documentação, relatório e entrega (Priority: P2)

O avaliador encontra no repositório o README com comandos de subir, testar, derrubar, recuperar
e limpar; o relatório em PDF com as oito etapas, capa, sumário, conclusão e referências ABNT; e
as evidências ligadas a cada afirmação.

**Why this priority**: a nota é atribuída pelo material entregue; não há apresentação oral.

**Independent Test**: seguir o README do zero em uma máquina limpa e conferir a lista de
verificação da seção 10 do enunciado.

**Acceptance Scenarios**:

1. **Given** um clone limpo, **When** o avaliador segue o README, **Then** consegue subir, demonstrar,
   derrubar/recuperar um nó e limpar tudo sem passos não documentados.
2. **Given** o relatório PDF, **When** é lido, **Then** contém uma seção por etapa na ordem do
   enunciado, cada afirmação apontando para um arquivo em `evidencias/`.

---

### Edge Cases

- Dois nós iniciam eleição ao mesmo tempo (ambos detectam o silêncio do líder).
- Um nó responde Ok, mas cai antes de anunciar-se Coordenador (o perguntador deve reiniciar a
  eleição após tempo de espera).
- O nó de menor número fica sozinho (todos os maiores caíram): ele se declara líder.
- Um Coordenador chega de um nó **menor** que o próprio receptor vivo (receptor deve contestar
  abrindo eleição, preservando a regra "o maior vivo vence").
- Mensagens de batimento atrasadas além do tempo-limite (falso positivo de falha).
- Partição de rede: um nó isolado continua achando que é líder enquanto o restante elege outro
  (dois líderes); ao curar, o sistema converge para um só.
- Um nó reinicia e perde todo o estado em memória (começa sem líder e abre eleição).
- O Nginx tenta encaminhar para um nó parado (deve tentar outro na rota geral; na rota por nó
  deve responder erro claro).

## Requirements *(mandatory)*

### Functional Requirements

**Algoritmo**

- **FR-001**: Cada nó MUST conhecer seu número e o endereço/número de todos os demais por
  configuração externa (identificador e lista de pares).
- **FR-002**: O líder MUST enviar batimentos a todos os demais em intervalo fixo configurável.
- **FR-003**: Um nó que não recebe batimento do líder além do tempo-limite configurável MUST
  suspeitar da falha e abrir eleição.
- **FR-004**: Ao abrir eleição, o nó MUST enviar Eleição somente aos nós de número maior e
  aguardar Ok por tempo configurável.
- **FR-005**: Sem nenhum Ok dentro da espera, o nó MUST declarar-se líder e enviar Coordenador a
  todos os demais.
- **FR-006**: Ao receber Eleição de um nó menor, o nó MUST responder Ok e abrir a própria
  eleição (se ainda não estiver em uma).
- **FR-007**: Se recebeu Ok mas nenhum Coordenador chega dentro de uma espera configurável, o nó
  MUST reiniciar a eleição.
- **FR-008**: Ao receber Coordenador, o nó MUST adotar o remetente como líder e encerrar a
  eleição em curso; se o remetente for menor que ele próprio, MUST abrir eleição para restaurar
  o maior vivo como líder.
- **FR-009**: Ao iniciar (inclusive após reinício), o nó MUST abrir eleição, de modo que o maior
  nó, ao voltar, retome a liderança.
- **FR-010**: Todos os tempos do algoritmo (batimento, tempo-limite, espera do Ok, espera do
  Coordenador) MUST ser configuráveis sem recompilar.
- **FR-011**: O estado de cada nó MUST ser protegido contra acesso simultâneo entre tarefas
  concorrentes do próprio nó.

**Contrato e entrada**

- **FR-012**: Cada nó MUST responder à verificação de vida com sucesso enquanto o processo está
  vivo.
- **FR-013**: Cada nó MUST expor seu estado em formato estruturado: próprio número, líder
  conhecido, se há eleição em curso, papel atual, momento do último batimento e contadores.
- **FR-014**: Deve existir uma única entrada pública que distribui as consultas gerais em
  rodízio entre os nós e oferece uma rota dedicada a cada nó.
- **FR-015**: As rotas internas do protocolo MUST NOT ser acessíveis pela entrada pública.
- **FR-016**: Cada nó MUST registrar cada evento do protocolo (envio/recebimento de Eleição, Ok,
  Coordenador, suspeita, vitória, adoção de líder) em log estruturado com horário e identificador
  da eleição, consultável também por rota de registro.

**Demonstração, experimentos e documentação**

- **FR-017**: Um script de demonstração MUST executar, sem intervenção: líder inicial → derrubar
  líder → novo líder → devolver o antigo, salvando saídas em `evidencias/`.
- **FR-018**: A partir dos registros MUST ser gerada uma linha do tempo das eleições (quem
  perguntou, quem respondeu, quem venceu), ordenada por tempo.
- **FR-019**: MUST existir pelo menos três experimentos de falha automatizados, cada um com
  previsão escrita antes, procedimento, resultado esperado, evidência e conclusão.
- **FR-020**: O experimento de isolamento MUST funcionar mesmo sem suporte do ambiente a
  emulação de rede avançada (alternativa documentada).
- **FR-021**: O README MUST conter comandos para subir, testar, derrubar um nó, recuperar,
  executar demonstração/experimentos e limpar tudo.
- **FR-022**: O relatório MUST ter capa, sumário, uma seção por etapa (1 a 8, na ordem do
  enunciado), conclusão e no mínimo quatro referências ABNT, além da declaração de uso de IA.

### Key Entities

- **Nó**: número (identidade e prioridade), pares conhecidos, líder conhecido, papel (líder,
  seguidor, candidato), eleição em curso, momento do último batimento, contadores de mensagens.
- **Mensagem do protocolo**: tipo (Batimento, Eleição, Ok, Coordenador), remetente,
  identificador de eleição, horário de envio.
- **Evento registrado**: horário, nó, tipo de evento, contraparte, identificador da eleição.
- **Experimento**: hipótese, procedimento, resultado esperado, observado, tempo medido,
  evidência, conclusão.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A partir de um clone limpo, o cluster fica totalmente saudável com um único comando
  em até 10 minutos (incluindo a primeira compilação) e em até 30 s nas execuções seguintes.
- **SC-002**: Após a queda do líder, 100% dos nós vivos apontam o mesmo novo líder em até 3 s
  com os tempos padrão.
- **SC-003**: Após o retorno do maior nó, ele volta a ser reconhecido por todos em até 2 s.
- **SC-004**: O script de demonstração roda do início ao fim sem erro em 3 execuções seguidas.
- **SC-005**: Três experimentos executados, cada um com veredito (confere/diverge) e evidência.
- **SC-006**: Todas as afirmações quantitativas do relatório apontam para um arquivo existente
  em `evidencias/`.
- **SC-007**: Todos os itens da lista de verificação da seção 10 do enunciado marcados.

## Assumptions

- Cluster com **4 nós** (o enunciado exige ≥ 3): torna o experimento 2 (queda do líder e do
  segundo maior) mais informativo, pois restam dois nós para disputar.
- Tempos padrão inspirados no exemplo da aula: batimento 250 ms, tempo-limite 900 ms, espera
  do Ok 400 ms, espera do Coordenador 1500 ms.
- Ambiente de avaliação: Linux (ou WSL2) com Docker Engine e Compose v2; bash e curl no host.
- Isolamento de rede via desconexão do contêiner da rede Docker (sempre disponível); atraso via
  `tc netem` quando o kernel suportar.
- Equipe de uma pessoa acumulando os papéis sugeridos (Infra, Aplicação, Testes, Relator);
  nomes reais preenchidos pela equipe.
- A abordagem B já foi informada ao professor.
