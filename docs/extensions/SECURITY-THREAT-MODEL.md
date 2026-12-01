# Modelo de ameaças — Sistema de extensões

**Status:** Revisão — modelo inicial documentado; validação técnica e prova de conceito pendentes  
**Escopo:** processos Node.js de extensões, Host C#, Extension API Bridge, IPC Windows Named Pipes, WebView2 e recursos locais  
**Plataforma inicial:** Windows  
**Branch:** `docs/extensions-threat-model`  
**Destino do PR:** `homologa`

> Este documento é um modelo arquitetural de ameaças, não uma certificação de segurança nem evidência de que os controles já estejam implementados. As fronteiras e os controles precisam ser validados por revisão especializada, protótipos e testes negativos.

## 1. Objetivo e critérios

Identificar os ativos que precisam ser protegidos, os atores e caminhos de ataque plausíveis, as fronteiras de confiança e os controles mínimos que deverão existir antes da execução de extensões de terceiros.

Objetivos de segurança:

- Impedir que uma extensão acesse dados, credenciais, processos ou recursos além do escopo explicitamente concedido.
- Conter falhas e comprometimento de uma extensão sem comprometer outras extensões ou o Host.
- Garantir que toda operação privilegiada seja mediada pelo Host, autenticada, autorizada e auditável.
- Evitar que a confiança no publicador, a verificação do Marketplace ou o consentimento do usuário sejam confundidos com isolamento técnico.
- Falhar de forma fechada quando um controle obrigatório não puder ser aplicado ou validado.

## 2. Escopo e ativos protegidos

| Ativo | Impacto de comprometimento | Proteção requerida |
|---|---|---|
| Código, configurações e dados dos projetos | Perda, alteração ou exposição de trabalho do usuário | Acesso mediado e escopado; ACLs; autorização por operação |
| Credenciais, tokens e segredos do usuário/Host | Tomada de contas e acesso a serviços externos | Não herdar ambiente/handles; armazenamento protegido; nunca expor ao runtime |
| Processo e memória do Host C# | Comprometimento de toda a aplicação | Menor privilégio, IPC validado, parser robusto, superfície reduzida |
| Processos de outras extensões | Movimento lateral e roubo de dados | Processo/AppContainer por extensão, ACLs e ausência de canais diretos |
| Sessões, credenciais e mensagens IPC | Falsificação, replay ou execução de chamadas não autorizadas | ACL, PID associado à instância supervisionada, handshake e autorização por chamada |
| Pacotes, manifesto e atualizações | Execução de código adulterado | Integridade, assinatura/verificação, revisão de atualização e rollback |
| Dados privados de cada extensão | Exposição ou adulteração entre extensões | Diretório e identidade de sandbox próprios |
| Disponibilidade do Lumenion | DoS, consumo excessivo ou reinícios em loop | Job Objects, quotas, filas limitadas, timeouts e circuit breaker |
| Interface e estado de segurança | Phishing, falsos consentimentos e ocultação de avisos | UI de autorização controlada pelo Host; conteúdo de extensão tratado como não confiável |

## 3. Atores e pressupostos

### Atores considerados

1. **Extensão maliciosa:** código publicado deliberadamente para obter dados, executar ações ou persistir.
2. **Extensão comprometida:** extensão legítima cujo pacote, dependência ou atualização foi adulterado.
3. **Publicador comprometido ou malicioso:** tenta distribuir uma versão maliciosa ou explorar confiança anterior.
4. **Extensão vulnerável:** código não intencionalmente malicioso que pode ser explorado por dados especialmente preparados.
5. **Extensão vizinha comprometida:** tenta acessar o processo, dados, IPC ou permissões de outra extensão.
6. **Entrada externa hostil:** projeto, arquivo, asset, resposta de rede ou evento criado para explorar parsers e handlers.
7. **Usuário local ou software local comprometido:** pode possuir privilégios no sistema fora do modelo de ameaça de uma extensão comum. A proteção contra administrador local malicioso não é garantida por este desenho.

### Pressupostos de confiança

- O Windows, o kernel e os mecanismos de segurança usados para impor AppContainer, tokens, ACLs e Job Objects fazem parte da base confiável (TCB).
- O Host C# e o Runtime Supervisor fazem parte da TCB. Uma falha explorável no Host pode comprometer a segurança global; por isso, a superfície do Host deve ser pequena e revisada.
- O processo de uma extensão, seus módulos, dependências e conteúdo de pacote são não confiáveis, mesmo quando a extensão é verificada no Marketplace.
- A UI e o conteúdo renderizado pela WebView2 são não confiáveis; a UI não pode criar ou aprovar permissões.
- O consentimento do usuário é uma decisão de política, não uma barreira técnica. Ele nunca substitui o enforcement do sistema operacional.
- O modelo não promete resistência a um administrador local malicioso, kernel comprometido, vulnerabilidade desconhecida do Windows ou comprometimento completo do Host.

## 4. Fronteiras de confiança

```mermaid
flowchart TB
    U[Usuário e UI confiável do Lumenion]
    H[Host C# / Runtime Supervisor / Permission Broker]
    B[Extension API Bridge e Event Broker]
    E1[Processo Node.js — Extensão A]
    E2[Processo Node.js — Extensão B]
    W[WebView2 da extensão]
    OS[Windows: AppContainer, tokens, ACLs, Job Objects]
    R[Arquivos, projetos, rede e recursos do SO]

    U -->|consentimento explícito| H
    E1 <-->|Named Pipe autenticado + JSON-RPC| B
    E2 <-->|Named Pipe autenticado + JSON-RPC| B
    B <--> H
    W <-->|mensagens validadas e limitadas| H
    OS -. impõe isolamento .-> E1
    OS -. impõe isolamento .-> E2
    OS -. impõe isolamento .-> W
    H -->|operações mediadas| R
    E1 -. sem acesso direto .-> E2
    E1 -. sem acesso direto .-> R
```

Regras:

- A extensão nunca recebe referências diretas a objetos internos do Host, Rust Core ou outra extensão.
- A extensão não recebe acesso direto ao Named Pipe de outra extensão.
- WebView2 e runtime Node.js são contextos distintos; a ponte entre eles valida origem, schema, tamanho, frequência e permissões.
- O acesso aos projetos e recursos do usuário ocorre por APIs mediadas sempre que possível. Uma capability concedida à API não deve, por si só, ampliar a ACL do sandbox.
- O Permission Broker e o Host aplicam autorização por chamada, enquanto o Windows impõe as restrições do processo. Os dois controles são necessários.

## 5. Cenários de ameaça e controles

| ID | Cenário | Impacto | Controles obrigatórios | Evidência de validação |
|---|---|---|---|---|
| TM-01 | Extensão tenta ler arquivos fora do diretório privado | Exposição de dados | AppContainer, token restrito, ACLs; sem acesso amplo ao perfil do usuário | Testes de leitura em caminhos de usuário, projetos e sistema devem falhar |
| TM-02 | Extensão tenta modificar o pacote ou arquivos de outra extensão | Persistência/adulteração | Pacote somente leitura; diretório gravável isolado; ACLs por identidade | Escrita cruzada deve falhar |
| TM-03 | Extensão tenta ler variáveis de ambiente, tokens ou handles herdados | Roubo de credenciais | Ambiente limpo; handles explicitamente enumerados; nenhum segredo no processo | Inspecionar ambiente e handles; canários de segredo não podem ser acessados |
| TM-04 | Extensão tenta abrir conexão de rede ou escutar porta | Exfiltração/servidor não autorizado | Rede negada por padrão no AppContainer; exceção mediada, escopada e validada | Testes outbound/inbound e loopback devem falhar sem capability |
| TM-05 | Extensão inicia processo filho, shell ou binário auxiliar | Escape de política/execução arbitrária | Sem criação de processos por padrão; Job Object; Node Permission Model complementar; capability separada e mediada | Spawn, shell e processo filho devem falhar no perfil padrão |
| TM-06 | Extensão tenta acessar processo, janela, dispositivo ou credencial do usuário | Espionagem/roubo | AppContainer e ausência de capacidades; APIs do Host com consentimento específico | Testes de acesso a processos, dispositivos e credenciais |
| TM-07 | Extensão forja chamada JSON-RPC ou se conecta ao pipe de outra extensão | Escalada lateral | ACL por canal, validação PID/instância, handshake, identidade derivada pelo Host, autorização por método | Conexão cruzada e chamadas com identidade forjada devem ser rejeitadas |
| TM-08 | Extensão envia frame gigante, JSON profundo, IDs duplicados ou floods | DoS e corrupção de estado | Limite de frame, parser limitado, filas/concorrência limitadas, rate limit, timeout | Fuzzing, testes de carga e asserts de memória/CPU |
| TM-09 | Extensão explora parser ou handler do Host por params/eventos | Comprometimento do Host | Schema estrito, allowlist de métodos, validação de tamanho/tipo, desserialização segura, redução da superfície | Fuzzing de IPC, eventos e entradas de arquivo |
| TM-10 | Extensão A tenta invocar exports ou ler dados da extensão B sem autorização | Vazamento e abuso entre extensões | Proxy do Extension Manager, identidade origem/destino, consentimento por função, schemas | Testes negativos de chamada e enumeração |
| TM-11 | Pacote ou atualização é adulterado após verificação | Execução de código não aprovado | Hash/integridade, assinatura e cadeia de confiança a definir; revalidação de cada versão | Alteração de pacote deve invalidar a verificação/instalação |
| TM-12 | Extensão usa UI falsa para solicitar credenciais ou esconder alertas | Phishing e consentimento enganoso | Diálogos de permissão exclusivamente no Host; origem e publisher exibidos; WebView sem APIs privilegiadas | UI de extensão não pode criar diálogos privilegiados ou simular estado oficial |
| TM-13 | Extensão consome CPU, memória, processos ou filas indefinidamente | Indisponibilidade | Job Objects, quotas, backpressure, timeout, suspensão e circuit breaker | Testes de stress e encerramento de grupo |
| TM-14 | Extensão tenta escapar por native addon, FFI, WASI, Inspector ou worker | Aumento da superfície e bypass | Bloqueio por padrão; Node Permission Model adicional; política de runtime fixada | Cada mecanismo deve ser testado e negado no perfil padrão |
| TM-15 | Runtime cai durante operação e a operação é repetida indevidamente | Corrupção/perda de dados | Sem retry automático não idempotente; nova sessão IPC; reconciliação por operação | Testes de queda antes/depois do efeito e validação do resultado indeterminado |
| TM-16 | Vulnerabilidade no Windows, Node.js, WebView2 ou dependência nativa | Escape/comprometimento | Atualizações de segurança, versões suportadas, defesa em profundidade, resposta a vulnerabilidades | Processo de atualização, inventário de versões e testes de regressão |

## 6. Política de capacidades e autorização

- O manifesto declara capacidades solicitadas, mas não concede nenhuma delas.
- A aprovação do usuário habilita uma política da Extension API; o Host ainda deve verificar o escopo, a identidade e a autorização em cada chamada.
- A política do sandbox do Windows é independente e pode ser mais restritiva. A autorização da API nunca remove automaticamente uma restrição do AppContainer, token ou ACL.
- Capacidades sensíveis (rede, processos, arquivos, dispositivos, acesso a projetos) devem ter escopo mínimo e finalidade apresentada ao usuário.
- Quando uma capacidade exigir uma exceção de OS, ela deve passar por revisão técnica específica, justificar o recurso exato e demonstrar enforcement verificável. Não se deve conceder uma capability ampla por conveniência.
- Se o recurso não puder ser concedido com escopo seguro, a funcionalidade deve permanecer indisponível; não executar a extensão fora do sandbox como fallback.
- Permissões persistentes devem ser revogáveis, auditáveis e reaplicadas após atualização relevante do pacote.

## 7. Defesa em profundidade e observabilidade

Camadas mínimas:

1. Validação do pacote e manifesto antes da instalação/ativação.
2. Identidade própria e processo separado por extensão.
3. AppContainer, token restrito, Job Object e ACLs próprias.
4. Ambiente de processo limpo, sem segredos ou handles arbitrários.
5. Node.js Permission Model como proteção complementar contra uso acidental de recursos.
6. IPC autenticado, schemas estritos, autorização por operação e limites.
7. APIs mediadas para arquivos, projetos, rede, processos e exports entre extensões.
8. Logs de segurança e métricas sem registrar segredos ou conteúdo sensível por padrão.
9. Suspensão, encerramento de grupo, atualização e recuperação controlados.

Eventos auditáveis incluem: instalação/atualização, hash e publisher do pacote, concessão/revogação de permissões, criação/validação do sandbox, falhas de autenticação, rejeições de schema, tentativas de acesso negado, quotas excedidas, suspensão, reinício e encerramento.

Os registros devem identificar extensão, versão, sessão, capability/método, decisão e correlationId. Dados sensíveis, argumentos privados, tokens e conteúdo integral de arquivos não devem ser registrados por padrão.

## 8. Requisitos de aceitação antes da implementação de produção

A prova de conceito deverá demonstrar, em Windows suportado:

- O processo Node é criado com AppContainer e token esperados, e sua identidade é validada pelo Host.
- O processo é associado ao Job Object antes de executar código da extensão.
- O processo não herda variáveis, handles ou diretórios privilegiados indevidos.
- O Named Pipe dedicado funciona com as ACLs mínimas e handshake definido, sem abrir TCP local.
- A extensão não consegue ler/escrever arquivos fora do sandbox nem acessar diretórios de outra extensão.
- Rede, processos filhos, Inspector, native addons, FFI, WASI, dispositivos e credenciais são bloqueados no perfil padrão.
- A extensão não consegue abrir pipes de outras extensões, forjar identidade ou contornar a autorização por método.
- Limites de CPU, memória, processos, filas e tamanho de frame são impostos e observáveis.
- A terminação do processo encerra descendentes e invalida IPC/credenciais.
- Falha em criar ou validar qualquer controle obrigatório impede a execução; não há fallback silencioso para processo sem isolamento.
- Compatibilidade de Node.js, libuv, Named Pipes e módulos nativos é testada na versão exata do runtime que será distribuída.

A revisão deve incluir testes negativos automatizados, fuzzing de IPC, testes de carga, cenários de falha e revisão por pessoa com experiência em segurança Windows. O resultado deve ser registrado como evidência, incluindo limitações conhecidas.

## 9. Riscos residuais e limites

- AppContainer, Restricted Tokens e Job Objects reduzem a superfície e o impacto, mas não tornam impossível uma vulnerabilidade de escape no Windows ou em componentes nativos.
- O Host C# continua sendo parte crítica da base confiável. Uma falha de execução arbitrária no Host pode invalidar as garantias das extensões.
- O modelo não protege contra administrador local malicioso, kernel comprometido ou acesso físico com capacidade de adulterar o sistema.
- Uma capability de rede ou processo pode aumentar significativamente a superfície de ataque; deve ser tratada como exceção de alto risco.
- Compatibilidade real de Node.js/libuv com AppContainer e Named Pipes precisa ser demonstrada por protótipo, não presumida.
- O Node.js Permission Model não é uma sandbox para código malicioso; a própria documentação do Node.js declara que código hostil pode contorná-lo. Ele é somente uma camada adicional para reduzir erros de código confiável.
- Assinatura e verificação do Marketplace, política de atualização, gestão de credenciais IPC e quotas definitivas ainda dependem de especificações próprias.

## 10. Referências técnicas

- Microsoft Learn — [AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation): fronteiras de isolamento de credenciais, arquivos, rede, processos e dispositivos.
- Microsoft Learn — [Launch an AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer): criação de perfil, capacidades e inicialização do processo.
- Microsoft Learn — [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects): limites de recursos e gerenciamento de grupos de processos.
- Node.js — [Permission Model](https://nodejs.org/api/permissions.html): limitações explícitas do mecanismo e ausência de garantia contra código malicioso.

## 11. Histórico de implementação e revisão

| Estado | Descrição | Evidência |
|---|---|---|
| Concluído | Levantamento de ativos, atores e fronteiras | Seções 2 a 4 |
| Concluído | Cenários de ameaça e controles iniciais | Seção 5 |
| Concluído | Política de capacidades e defesa em profundidade | Seções 6 e 7 |
| Em desenvolvimento | Transformar requisitos em testes automatizados e prova de conceito | Seção 8 |
| Revisão | Revisão especializada do modelo de ameaças e riscos residuais | Seções 8 e 9 |
| Não iniciado | Implementação do sandbox e integração ao Runtime Supervisor | Depende da revisão e da prova de conceito |

Nenhum código de produto foi alterado nesta etapa.
