# Arquitetura do sistema de extensões

**Status:** Em desenvolvimento — especificação arquitetural  
**Escopo deste documento:** registrar decisões aprovadas e propostas ainda pendentes antes da implementação.  
**Plataforma-alvo inicial:** Windows  
**Branch de trabalho:** `docs/extensions-windows-sandbox`  
**Destino do PR:** `homologa`

> Este documento descreve o contrato arquitetural planejado. Não representa funcionalidades já implementadas.

## 1. Objetivos e princípios

O sistema de extensões deve permitir que desenvolvedores ampliem o Lumenion por meio de TypeScript, mantendo a engine protegida, extensível e independente da linguagem usada internamente.

Princípios:

- Extensões usam TypeScript, compilado para JavaScript.
- Extensões não acessam diretamente serviços internos C# ou módulos Rust.
- Toda capacidade da engine é exposta por contratos públicos versionados e pela Extension API Bridge.
- O Extension Manager controla instalação, validação, ciclo de vida, permissões, recursos e comunicação.
- Falhas de uma extensão não podem derrubar a engine.
- Recursos sensíveis exigem autorização explícita e auditável.
- A arquitetura deve permitir evolução incremental sem quebrar extensões compatíveis.

## 2. Plataforma e arquitetura interna

### 2.1 Plataforma

A primeira plataforma oficialmente considerada é **Windows**. A arquitetura não deve assumir suporte multiplataforma nesta etapa.

### 2.2 Arquitetura híbrida C# + Rust

Decisão aprovada: manter uma arquitetura híbrida.

- **C# Host:** aplicação MAUI/Blazor, integração com Windows, serviços da aplicação, gerenciamento de extensões e coordenação do ciclo de vida.
- **Rust Core:** módulos internos que comprovadamente se beneficiem de processamento intensivo, controle de memória, paralelismo ou operações de baixo nível.
- **React + TypeScript:** interface do Lumenion e interfaces nativas disponibilizadas às extensões.
- **TypeScript/JavaScript:** linguagem e formato de execução das extensões.

A introdução de Rust será incremental e orientada por necessidade medida. Não está aprovada uma reescrita integral do host em Rust. A comunicação C# ↔ Rust deverá ocorrer por uma fronteira nativa bem definida (por exemplo, FFI), com contratos estáveis.

## 3. Componentes do sistema

1. **Extension API / SDK:** contratos públicos TypeScript, tipos, interfaces e documentação para desenvolvedores.
2. **Extension Manager:** instalação, validação, ativação, desativação, atualização, desinstalação, dependências, permissões e recursos.
3. **Extension Runtime:** executa o JavaScript produzido a partir do TypeScript.
4. **Extension API Bridge:** valida e encaminha chamadas entre extensões e os serviços internos do Lumenion.
5. **Extension Event Broker:** valida publicação, inscrição e entrega de eventos.
6. **API Compatibility Resolver:** resolve aliases e adaptações explicitamente registradas entre versões da API.
7. **Marketplace:** catálogo, publicação, distribuição e atualização de pacotes.
8. **Interface Host:** renderiza componentes nativos e hospeda interfaces independentes em WebView isolada.

Nenhuma extensão deve receber referências diretas a objetos internos do host, C# ou Rust.

## 4. Interfaces das extensões

Decisão aprovada: oferecer ambos os modelos.

### 4.1 Componentes nativos

O SDK disponibilizará componentes integrados à interface do Lumenion, como menus, comandos, botões, painéis, abas, campos e notificações. O host controla renderização, estilo e ciclo de vida.

### 4.2 Interface independente

Extensões poderão fornecer HTML, CSS e JavaScript/TypeScript para interfaces próprias, hospedadas em uma WebView isolada. A interface não terá acesso direto ao sistema operacional ou aos serviços internos; utilizará apenas canais controlados da Extension API.

Uma extensão poderá combinar os dois modelos.

## 5. Pacotes e Marketplace

A interface inicial de Marketplace já existe no produto e deverá ser desenvolvida, não substituída por uma nova área.

O Marketplace será o principal canal de descoberta, instalação e atualização. A instalação manual por pacote continuará possível.

Formato de pacote proposto: `.lumenion-extension`.

Estrutura ilustrativa:

```text
example.lumenion-extension
├── manifest.json
├── extension.js
├── ui/
│   ├── index.html
│   ├── styles.css
│   └── app.js
├── assets/
└── README.md
```

O manifesto deverá declarar, no mínimo, identidade, versão, autor, descrição, versão da engine/API, pontos de entrada, dependências, permissões, eventos e exports públicos.

### 5.1 Publicação

Decisão aprovada: Marketplace aberto a desenvolvedores externos, com verificação e moderação.

Estados editoriais propostos:

- **Verificada:** passou pela análise técnica e de segurança definida pelo Lumenion.
- **Não verificada:** publicada sem aprovação oficial; deve ser identificada claramente.
- **Rejeitada:** não distribuída pelo catálogo.
- **Suspensa:** retirada temporariamente por risco ou violação.

A marca de verificação não concede privilégios adicionais nem substitui o consentimento de permissões. Cada atualização deve ser reavaliada.

## 6. Manifesto, instalação e ciclo de vida

O manifesto será a fonte declarativa de metadados e capacidades solicitadas. A instalação não implica ativação nem execução automática.

Estados distintos:

- **Instalada:** pacote presente e validado.
- **Ativada:** extensão autorizada e habilitada.
- **Em execução:** runtime efetivamente iniciado.

O comportamento de inicialização será declarado pela extensão e respeitará as configurações e escolhas do usuário. A implementação deverá definir callbacks de ciclo de vida (por exemplo, carregar, ativar, desativar e descarregar) no contrato do SDK.

## 7. Runtime JavaScript e isolamento

Decisão aprovada: **Node.js + V8, com um processo separado por extensão**.

- TypeScript será compilado para JavaScript executado pelo Node.js.
- Cada extensão terá seu próprio processo Node.js. Não haverá compartilhamento de memória de execução entre extensões.
- O mesmo runtime distribuído pelo Lumenion poderá ser utilizado por todos os processos, mas cada extensão terá ciclo de vida, identidade, limites e falhas isolados.
- Um **Runtime Supervisor**, coordenado pelo Host C#, será responsável por iniciar, monitorar, suspender e encerrar os processos, além de administrar versões, recursos e ciclo de vida.
- Extensões não terão acesso direto a objetos internos do host ou de outras extensões; utilizarão a Extension API Bridge e canais IPC autenticados e validados.
- Interfaces independentes serão hospedadas em WebView2, separadas do processo lógico Node.js e sem acesso direto ao sistema operacional ou aos serviços internos.
- Extensões que solicitem capacidades sensíveis (por exemplo, execução de comandos ou processos externos) estarão sujeitas a restrições adicionais do Windows, a serem especificadas e testadas.

**Requisito de segurança:** node:vm, worker_threads, contextos V8 e iframes não serão tratados isoladamente como fronteiras de segurança entre extensões não confiáveis. A separação principal será feita por processo do sistema operacional, reforçada por controles de identidade, permissões, limites de recursos e IPC. A política concreta de sandbox do Windows ainda deverá ser detalhada na revisão de segurança.

### 7.1 Comunicação entre processos (IPC)

Decisão aprovada: **Windows Named Pipes como transporte, com JSON-RPC 2.0 como protocolo de mensagens**.

- Cada processo Node.js de extensão terá um canal IPC próprio, criado e administrado pelo Runtime Supervisor/Host C#.
- O canal será local ao sistema operacional; não será necessário abrir uma porta TCP para a comunicação entre o runtime e o host.
- JSON-RPC 2.0 padronizará chamadas de métodos, parâmetros, identificadores de requisição, respostas, erros e notificações.
- O Host C# será o ponto de mediação para chamadas à Extension API e para acesso a serviços internos ou módulos Rust.
- Chamadas entre extensões serão encaminhadas pelo host/Extension Manager; uma extensão não receberá acesso direto ao canal privado de outra.
- Cada conexão deverá ser associada a uma identidade de extensão e validada pelo host. A autorização será verificada em cada operação, não apenas no estabelecimento da conexão.
- Mensagens e parâmetros deverão obedecer a schemas versionados, limites de tamanho e políticas contra abuso, repetição e excesso de chamadas.
- Falhas, desconexões e timeouts deverão produzir erros controlados sem comprometer o host ou outros runtimes.

O uso de Named Pipes não substitui o sandbox do Windows nem a validação de permissões. ACLs, autenticação da identidade do processo, proteção contra sequestro de pipe, política de reconexão, timeouts e limites de mensagens ainda deverão ser detalhados na especificação de segurança.

### 7.2 Autenticação e identidade do canal IPC

Decisão aprovada: **ACL do Windows + verificação do PID + handshake criptográfico**.

O estabelecimento de cada canal IPC deverá passar pelas três camadas abaixo:

1. **ACL do Windows:** o Named Pipe será criado com uma lista de controle de acesso restritiva, permitindo conexão somente às identidades/processos autorizados para aquele runtime. As permissões deverão seguir o princípio do menor privilégio.
2. **Verificação do processo:** após a conexão, o Host deverá obter a identidade do processo cliente (incluindo PID) e compará-la com o processo Node.js que o Runtime Supervisor iniciou e registrou para aquela extensão. PID isolado não será tratado como prova criptográfica de identidade; deverá ser validado no contexto do processo supervisionado e de sua sessão de execução.
3. **Handshake criptográfico:** antes de aceitar mensagens JSON-RPC, Host e runtime executarão um desafio-resposta criptográfico com nonce de uso único. O mecanismo deverá vincular a prova à sessão/canal e rejeitar nonces reutilizados, respostas inválidas ou handshakes expirados.

A conexão somente será considerada autenticada após a aprovação de todas as camadas. Qualquer falha deverá encerrar/rejeitar o canal e gerar um registro de segurança sem expor segredos.

A autenticação identifica e valida o processo conectado; **não concede permissões de API**. O Host continuará verificando identidade, capacidade solicitada e autorização em cada operação. Segredos e material criptográfico deverão ser gerados, armazenados, rotacionados e descartados por mecanismos protegidos do host, nunca embutidos no pacote da extensão.

Detalhes ainda pendentes de especificação: algoritmo e parâmetros criptográficos, derivação/armazenamento de chaves ou credenciais, formato do handshake, associação entre PID e instância de processo, ACLs exatas, proteção contra pipe hijacking e corrida de conexão, expiração, reconexão e rotação.

### 7.3 Versionamento do contrato e estrutura lógica das mensagens

Decisão aprovada: **JSON-RPC 2.0 com metadados versionados do Lumenion**.

O protocolo de transporte e chamada continuará sendo JSON-RPC 2.0. O Lumenion manterá uma camada própria de metadados para identificar a versão do contrato da plataforma e permitir evolução independente dos módulos da Extension API.

Princípios aprovados:

- A versão do protocolo JSON-RPC permanece `2.0`; ela não será usada para representar a versão da API do Lumenion.
- Metadados específicos do Lumenion acompanharão as mensagens que precisem de contexto de contrato, incluindo a versão negociada do contrato do Lumenion e informações de correlação/diagnóstico necessárias.
- Os contratos e schemas serão versionados por módulo, permitindo que módulos evoluam sem exigir que todos compartilhem o mesmo número de versão.
- Durante o estabelecimento do canal autenticado, Host e runtime negociarão a compatibilidade das versões de contrato suportadas antes de liberar chamadas normais da API.
- O nome dos métodos não incorporará obrigatoriamente o número da versão (por exemplo, não será necessário criar `filesystem.v1.readFile` apenas para versionar o contrato).
- O Host validará formato, versão, método, parâmetros e resultado conforme os schemas registrados; mensagens inválidas ou incompatíveis serão rejeitadas antes de alcançar serviços internos.
- A negociação de compatibilidade não substitui a autorização por operação nem os controles de identidade do canal.

Exemplo ilustrativo de chamada com metadados do Lumenion:

```json
{
  "jsonrpc": "2.0",
  "id": "request-001",
  "method": "filesystem.readFile",
  "params": {
    "path": "project/config.json"
  },
  "meta": {
    "lumenionContract": "1.0",
    "requestId": "request-001"
  }
}
```

Exemplo ilustrativo de resposta JSON-RPC:

```json
{
  "jsonrpc": "2.0",
  "id": "request-001",
  "result": {
    "content": "{}"
  }
}
```

Os exemplos demonstram a intenção do contrato e não constituem ainda o schema definitivo. A especificação técnica deverá definir quais mensagens carregam metadados, o formato exato de negociação, a política para versões incompatíveis, os schemas de erro, correlação, notificações e limites de mensagens. Metadados adicionais não poderão ser usados para declarar identidade ou permissões confiáveis por si só; esses dados serão derivados e validados pelo Host a partir da sessão autenticada.

A comunicação com WebView2 é uma fronteira distinta: continuará usando o mecanismo de mensagens do WebView2, com validação de origem, conteúdo e schemas. Não se deve expor diretamente o pipe do runtime à interface web.


### 7.4 Modelo padronizado de erros IPC

Decisão aprovada: erros JSON-RPC 2.0 com códigos de domínio e dados estruturados do Lumenion.

O sistema preservará os códigos reservados pelo JSON-RPC 2.0 para erros de protocolo e utilizará a faixa de erros de servidor -32000 a -32099 para códigos definidos pelo Lumenion.

#### Códigos e categorias

| Código | Categoria | Significado |
|---:|---|---|
| -32700 | PROTOCOL | Erro de parsing JSON |
| -32600 | PROTOCOL | Requisição inválida |
| -32601 | PROTOCOL | Método não encontrado |
| -32602 | PROTOCOL | Parâmetros inválidos |
| -32603 | INTERNAL | Erro interno JSON-RPC |
| -32001 | AUTHENTICATION | Sessão ou identidade não autenticada |
| -32002 | PERMISSION | Capacidade ou operação não autorizada |
| -32003 | COMPATIBILITY | Contrato, módulo ou schema incompatível |
| -32004 | RESOURCE | Limite de recurso ou quota excedido |
| -32005 | EXECUTION | Operação solicitada falhou durante a execução |
| -32006 | EXTENSION | Extensão indisponível, encerrada ou em estado inválido |
| -32007 | INTERNAL | Falha interna do Host ou de um serviço do Lumenion |
| -32008 | RESOURCE | Limite de frequência ou excesso de chamadas |

Os códigos numéricos e as categorias são identificadores estáveis do contrato. Novos códigos poderão ser adicionados dentro da faixa reservada, sem reutilizar códigos já publicados. A mensagem textual é destinada à leitura humana e não deve ser interpretada por código da extensão; decisões programáticas devem usar o código e a categoria.

#### Estrutura de resposta

Erros definidos pelo Lumenion deverão incluir error.data com os campos padronizados:

- category: categoria estável do erro.
- retryable: indica se uma nova tentativa pode ser apropriada; não garante sucesso.
- correlationId: identificador gerado pelo Host para relacionar a resposta aos registros internos.
- details: objeto opcional e específico do código, limitado a campos públicos documentados.

Exemplo ilustrativo:

~~~json
{
  "jsonrpc": "2.0",
  "id": 42,
  "error": {
    "code": -32002,
    "message": "Operação não autorizada",
    "data": {
      "category": "PERMISSION",
      "retryable": false,
      "correlationId": "req-a82f91",
      "details": {
        "capability": "filesystem.write"
      }
    }
  }
}
~~~

#### Regras de segurança e tratamento

- O Host produz e valida os códigos de domínio; extensões não podem declarar sua própria identidade ou forjar erros confiáveis em nome do Lumenion.
- O campo message deve ser seguro para exposição e não conter segredos, caminhos internos, dados privados ou detalhes de implementação.
- Stack traces, exceções internas, argumentos sensíveis e detalhes técnicos completos permanecem nos logs protegidos do Host, associados ao correlationId.
- details deve seguir um schema público por código e conter somente dados necessários para a extensão reagir.
- Erros originados por exceções arbitrárias da extensão devem ser normalizados pelo Host; a exceção original não será retransmitida como contrato confiável.
- Erros de uma chamada devem ser localizados sempre que possível: uma falha de função ou módulo não deve encerrar toda a extensão automaticamente.
- Uma notificação JSON-RPC não recebe resposta. Se o emissor precisar confirmar sucesso ou falha, deverá usar uma chamada com id; falhas no processamento de notificações serão registradas pelo Host e disponibilizadas por mecanismo de diagnóstico/evento documentado.
- retryable=true não autoriza repetição ilimitada. A extensão deve respeitar limites, backoff e idempotência definidos pelo método.

A matriz estabelece a semântica inicial. Os schemas definitivos de details, política de retry/backoff, catálogo completo de erros por módulo e testes de conformidade serão especificados junto aos contratos de cada módulo.

### 7.5 Personalização visual da engine por extensões

O Lumenion poderá permitir que extensões contribuam com a aparência da aplicação por meio do Design System e do módulo público ui, conforme a proposta documentada em [Design System e personalização visual por extensões](../architecture/design-system-extension-theming.md).

A integração seguirá estas fronteiras:

- A contribuição visual será declarativa e validada pelo Host; o pacote de tema não executará código para ser interpretado.
- Extensões poderão registrar temas completos ou contribuições parciais somente quando os respectivos contratos e permissões forem disponibilizados.
- O Host/Theme Registry validará manifesto, versão do schema, permissões, allowlist de tokens, tipos, unidades, faixas e assets antes de registrar ou aplicar a contribuição.
- A ativação de tema de terceiros dependerá de escolha explícita do usuário, preview e possibilidade de rollback.
- A API de aparência será uma capacidade específica do módulo ui; não criará um runtime, canal IPC ou sistema de permissões paralelo.
- A contribuição visual não concede acesso a projetos, arquivos, processos, rede, DOM global ou serviços internos.
- CSS global arbitrário, JavaScript injetado, alteração da estrutura/ordem da interface central e ocultação de controles de segurança não serão permitidos pelo modelo inicial.
- Tokens essenciais de acessibilidade, foco, contraste e estados críticos permanecerão sob controle do Lumenion.
- Falha ou incompatibilidade de um tema deverá resultar em rejeição/rollback da contribuição, sem impedir a inicialização da engine.

A expressão “personalização da engine” neste contexto significa personalização da apresentação visual do Lumenion. Não significa permitir que uma extensão reescreva ou substitua o núcleo, o renderer, o runtime ou a lógica interna da engine. A evolução de componentes ou comportamento funcional exige APIs próprias, permissões específicas e revisão arquitetural separada.

O contrato definitivo de temas, tokens, permissões e API permanece acompanhado pelo documento e TODO do Design System. Esta seção integra essa capacidade à arquitetura geral de extensões, sem declarar implementados os mecanismos descritos.


### 7.6 Robustez, enquadramento e recuperação do IPC

Esta seção define o comportamento de transporte e recuperação dos canais Windows Named Pipes. Os valores indicados como padrão inicial deverão ser confirmados por testes de carga, segurança e interoperabilidade antes da implementação de produção.

#### Enquadramento das mensagens

- O Named Pipe utilizará modo byte; limites de leitura do sistema operacional não serão tratados como limites de mensagem.
- Cada frame terá cabeçalho fixo de 4 bytes contendo o tamanho do payload em inteiro sem sinal, big-endian, seguido pelo payload JSON codificado em UTF-8.
- Cabeçalho e payload deverão ser lidos integralmente; leituras parciais são esperadas e não representam, por si só, erro.
- O enquadramento será aplicado também às mensagens do handshake e da negociação de contrato, antes da liberação de chamadas normais.
- O limite inicial recomendado é de 1 MiB por frame, excluindo o cabeçalho. O Host poderá impor limites menores por método/capacidade e um limite global configurável, mas nenhuma extensão poderá elevar o teto global.
- O receptor validará o tamanho anunciado antes de alocar o buffer. Tamanho zero, tamanho acima do limite, overflow ou frame malformado implicam rejeição e encerramento do canal.
- Após receber o payload completo, o Host valida UTF-8, JSON, profundidade/estrutura permitida, envelope JSON-RPC, versão negociada, método e schema dos parâmetros.
- Escritas no mesmo canal serão serializadas para impedir interleaving de frames. Desconexão durante cabeçalho ou payload invalida o frame e encerra o canal; não se tenta retomar o frame em nova conexão.

#### Chamadas, prazos e cancelamento

- O Host aplicará deadline por chamada, com política padrão inicial de 30 segundos para operações IPC comuns. Métodos poderão declarar limites menores ou maiores quando justificado pelo contrato.
- Operações longas deverão preferir modelo assíncrono: a chamada inicial valida e agenda o trabalho, devolve um identificador de operação e o progresso/conclusão é comunicado por eventos ou consulta de estado. Não manter uma chamada IPC aberta indefinidamente.
- Ao expirar o deadline, o Host concluirá a chamada com erro de timeout padronizado e solicitará cancelamento cooperativo quando aplicável.
- O cancelamento será uma notificação JSON-RPC definida pelo Lumenion, `lumenion.cancelRequest`, contendo o identificador da chamada-alvo. A notificação de cancelamento não recebe resposta JSON-RPC.
- O cancelamento é cooperativo: não garante interrupção imediata, rollback ou reversão de efeitos já confirmados. Métodos que suportam cancelamento deverão documentar pontos seguros de interrupção.
- O Host distinguirá timeout, cancelamento solicitado, cancelamento confirmado e operação concluída antes da chegada do cancelamento. Uma chamada cancelada não poderá ser automaticamente repetida.
- IDs de requisição deverão ser únicos entre as chamadas em andamento de uma sessão autenticada. Respostas desconhecidas, duplicadas ou fora da sessão serão descartadas e registradas como violação do protocolo.

#### Filas, concorrência e backpressure

- Cada canal terá filas limitadas de entrada e saída, com limites por quantidade de mensagens e bytes acumulados.
- Padrões iniciais recomendados por extensão: até 64 chamadas simultâneas, fila de saída de até 256 mensagens e orçamento de 4 MiB para mensagens enfileiradas. São limites iniciais de engenharia e deverão ser ajustados com medições.
- O Host aplicará limites globais adicionais para que filas e chamadas de todas as extensões não ultrapassem o orçamento global.
- Ao atingir um limite, o Host aplicará backpressure e rejeitará novas operações com erro de recurso/frequência apropriado (por exemplo, -32008), sem crescimento ilimitado de memória.
- Notificações que não possam ser enfileiradas poderão ser descartadas somente conforme política explícita do evento; eventos críticos deverão usar confirmação por chamada ou mecanismo durável apropriado.
- A ordenação será preservada por canal para frames enviados. Não haverá garantia de ordenação global entre canais ou operações assíncronas concorrentes.
- A fila de uma extensão não poderá bloquear leitura, escrita ou processamento de outras extensões.

#### Desconexão e recuperação

- Toda desconexão invalida a sessão IPC, suas credenciais de sessão e o estado de negociação. A reconexão cria novo canal, repete ACL/PID/handshake e negocia novamente o contrato antes de aceitar chamadas.
- Chamadas em andamento no canal perdido serão concluídas localmente como falha de transporte/extensão indisponível. O Host não retransmitirá automaticamente operações que possam ter produzido efeitos.
- Retry automático só será permitido quando o método declarar explicitamente semântica idempotente/repetível e a política do Host autorizar. Caso contrário, a extensão chamadora receberá resultado indeterminado e decidirá como reconciliar o estado.
- O Runtime Supervisor poderá reiniciar somente o processo afetado, sem reiniciar o Host ou outros runtimes, desde que a falha não indique comprometimento do próprio Host.
- Política inicial recomendada de reinício: backoff exponencial com jitter (aproximadamente 1, 2, 4, 8, 16 e até 30 segundos), limitado a 5 tentativas em uma janela de 5 minutos. Após exceder o limite, aplicar circuit breaker, marcar a extensão como falha/suspensa e exigir intervenção do usuário ou uma janela de recuperação definida pelo Host.
- Falhas de autenticação, tentativa de sequestro do pipe, frames deliberadamente inválidos ou violações repetidas de protocolo não devem provocar ciclos automáticos ilimitados de reinício; o Host registrará evento de segurança e suspenderá o processo conforme a política de risco.
- Antes de reiniciar, o Supervisor encerrará o processo antigo, invalidará seu canal e credenciais, garantirá que o processo não permaneça ativo e só então criará nova instância autenticada.
- Estado durável necessário à recuperação deverá ser salvo por APIs explícitas. Memória do processo, filas IPC e chamadas pendentes não são estado durável.

#### Observabilidade e isolamento de falhas

- Cada chamada, frame rejeitado, timeout, cancelamento, desconexão e tentativa de reinício terá contexto de correlação nos logs protegidos do Host.
- Logs registrarão extensão, sessão, método, tamanho do frame, duração, resultado e motivo técnico sem registrar segredos ou conteúdo sensível por padrão.
- Métricas por extensão e globais incluirão chamadas ativas, tamanho das filas, bytes enfileirados, latência, timeouts, rejeições por limite, desconexões e reinícios.
- Um frame inválido encerra apenas o canal/processo responsável, salvo evidência de falha sistêmica no Host.
- Erros de transporte serão mapeados para o catálogo de erros IPC já definido, sem expor detalhes internos do Windows ou stack traces à extensão.

A especificação estabelece padrões iniciais para permitir implementação e testes. Tamanhos, quotas, prazos e política de reinício deverão ser calibrados por testes de carga, cenários de falha e revisão de segurança; a implementação não poderá enfraquecer os limites globais nem fazer retry de operações não idempotentes.


### 7.7 Sandbox e isolamento dos processos de extensão no Windows

Esta seção define a política inicial de isolamento do processo Node.js de cada extensão. O sandbox do sistema operacional é uma fronteira de segurança independente das permissões da Extension API: conceder uma capacidade ao usuário não remove automaticamente as restrições do Windows.

#### Camadas de isolamento

O modelo adotará defesa em profundidade, com responsabilidades distintas:

1. **AppContainer — fronteira preferencial para extensões não confiáveis.** Cada extensão executada deverá receber uma identidade de AppContainer própria, sem capacidades opcionais por padrão. O Host concederá somente recursos explicitamente necessários e aprovados. A ausência de acesso à rede, arquivos do usuário, Registro, dispositivos e outros processos será o padrão; qualquer exceção deverá ser justificada, escopada e testada.
2. **Restricted Token — redução adicional de privilégios.** O Host deverá criar o processo com token restrito, removendo privilégios desnecessários, desabilitando SIDs que não devam conceder acesso e aplicando SIDs restritivos específicos quando apropriado. O token deverá ser validado antes da liberação do processo. Restricted Token não será tratado como substituto de AppContainer nem como mecanismo suficiente para bloquear rede.
3. **Job Object — controle de ciclo de vida e recursos.** Cada extensão terá Job Object próprio para controlar o processo e seus descendentes, impor limites de memória/CPU/processos quando suportados e permitir encerramento do grupo. O Job Object não será considerado uma fronteira de autorização para arquivos, rede ou credenciais.
4. **ACLs e diretórios isolados.** Arquivos e diretórios usados pela extensão terão ACLs explícitas. O pacote instalado será somente leitura para o runtime; dados graváveis ficarão em diretório privado da extensão. Projetos e arquivos do usuário serão acessados preferencialmente por APIs mediadas pelo Host, não por acesso amplo ao caminho físico.
5. **Node.js Permission Model — defesa adicional.** O runtime será iniciado com `--permission` e sem concessões amplas por padrão, quando compatível com a versão Node.js fixada pelo Lumenion. A lista de permissões será mínima e derivada das capacidades efetivamente habilitadas. Esse mecanismo é uma camada complementar, não uma fronteira contra código malicioso: a própria documentação do Node.js alerta que código hostil pode contorná-lo.

A combinação efetiva e as concessões de AppContainer serão aplicadas pelo Host antes de executar qualquer código da extensão. Se o perfil de isolamento obrigatório não puder ser aplicado, a extensão não será iniciada em modo de execução não confiável; o Host deverá falhar de forma fechada e apresentar diagnóstico seguro.

#### Criação e supervisão do processo

O fluxo de inicialização deverá seguir esta ordem lógica:

1. Resolver identidade da extensão, versão do runtime, perfil de sandbox e permissões aprovadas.
2. Criar ou recuperar o perfil AppContainer exclusivo da extensão e preparar ACLs mínimas para os recursos estritamente necessários.
3. Criar o Job Object da extensão e configurar limites e encerramento de descendentes.
4. Preparar um ambiente de processo limpo, sem herdar variáveis sensíveis, credenciais, handles arbitrários, diretório de trabalho privilegiado ou opções Node.js controladas pela extensão.
5. Criar o processo Node.js suspenso, usando o token restrito e o perfil AppContainer exigidos pela política.
6. Associar o processo ao Job Object antes de permitir execução de código.
7. Configurar somente os handles IPC explicitamente necessários, sem herança indiscriminada de handles.
8. Validar PID, identidade do processo, estado do sandbox e associação ao Job Object; então retomar o processo e iniciar o handshake IPC já definido.

O Host deverá manter controle dos handles do processo e do Job Object. O encerramento da extensão deverá encerrar todo o grupo de processos e invalidar canal, credenciais e sessão IPC. Processos filhos não serão permitidos por padrão; a capacidade de iniciar processos externos permanecerá mediada por API específica e não será concedida por simples consentimento genérico.

#### Políticas padrão por recurso

| Recurso | Política padrão |
|---|---|
| Arquivos do pacote | Leitura; sem modificação pelo runtime |
| Dados privados da extensão | Leitura e gravação somente no diretório próprio |
| Arquivos de projetos | Sem acesso direto amplo; usar APIs do Host e autorizações por operação/diretório |
| Arquivos pessoais e credenciais do usuário | Negado |
| Registro do Windows | Negado, exceto acesso técnico estritamente necessário e explicitamente concedido |
| Rede de saída/entrada | Negada no sandbox; liberação somente por capability específica, escopo de destino e política do Host/Windows |
| Processos filhos | Negado por padrão |
| Native addons, FFI, WASI e depuração/Inspector | Negados por padrão; exceções exigem revisão técnica e perfil específico |
| Dispositivos, câmera, microfone e outros recursos do sistema | Negados por padrão |
| Pipes de outras extensões | Negado; comunicação entre extensões passa pelo Host/Event Broker |

A permissão do usuário é necessária, mas não suficiente: o Host deverá confirmar que a concessão pode ser aplicada pelo mecanismo de isolamento do Windows. Se uma capability não puder ser limitada ao escopo prometido, ela não será disponibilizada naquele perfil.

#### Rede e capacidades opcionais

A rede será negada por padrão no nível do sistema operacional, e não apenas por ausência do módulo `network` no SDK. A liberação deverá usar capabilities do AppContainer e/ou política de filtragem do Windows gerenciada pelo Host, com escopo mínimo. Uma permissão de rede não poderá significar acesso irrestrito a qualquer destino, porta ou servidor local.

O perfil AppContainer deverá evitar concessões genéricas de Internet, Intranet ou atuação como servidor. Acesso a loopback, serviços locais, DNS e endpoints específicos exigirá avaliação separada. Caso o Host não consiga aplicar e verificar uma política de rede efetiva, a capability de rede permanecerá indisponível.

#### Compatibilidade do AppContainer com Node.js e IPC

AppContainer é o perfil de isolamento preferencial, mas a compatibilidade concreta com Node.js, libuv, módulos nativos, WebView2 e Named Pipes deverá ser demonstrada por uma prova de conceito. O canal IPC atual continuará sendo Named Pipes; a implementação deverá validar ACLs para a identidade AppContainer e o namespace de pipe apropriado, sem ampliar o acesso a outros canais.

Há relatos e correções específicas no ecossistema Node.js/libuv sobre criação de pipes dentro de AppContainer. Portanto, a versão exata do Node.js/libuv será fixada e testada; não se presumirá que qualquer versão funcione corretamente. Se houver incompatibilidade, a resposta será corrigir/atualizar o runtime ou adaptar o broker IPC com revisão de segurança — nunca remover silenciosamente o isolamento exigido para fazer a extensão iniciar.

#### Perfis operacionais

- **Padrão não confiável:** AppContainer + Restricted Token + Job Object + ACLs isoladas + Node Permission Model; sem rede, processos filhos ou capabilities opcionais.
- **Capacidades aprovadas:** mantém as camadas anteriores e acrescenta somente recursos específicos, com escopo e consentimento próprios. O Host verifica que cada concessão é aplicável no Windows.
- **Desenvolvimento/diagnóstico:** pode oferecer logs e inspeção controlados, mas não será usado como justificativa para executar extensões de terceiros fora do sandbox. Qualquer relaxamento deverá ser explícito, visível e restrito a extensões locais confiáveis; não poderá ser herdado pelo Marketplace nem ativado silenciosamente.

Não haverá modo de fallback silencioso que execute uma extensão não confiável sem a fronteira de isolamento obrigatória. Extensões com necessidades incompatíveis deverão permanecer indisponíveis até existir um perfil seguro suportado.

#### Testes obrigatórios antes da implementação de produção

A prova de conceito e a revisão de segurança deverão verificar, no mínimo:

- leitura/escrita fora do diretório privado e do pacote da extensão;
- acesso a arquivos de projeto sem concessão e com concessão limitada;
- leitura de credenciais, variáveis de ambiente e dados de outros usuários;
- acesso ao Registro, dispositivos, rede externa, loopback e serviços locais;
- criação de processos filhos, injeção em outros processos e acesso a handles;
- tentativa de conectar-se aos pipes de outras extensões ou falsificar a identidade IPC;
- encerramento de processo principal e descendentes ao fechar o Job Object;
- limites de CPU, memória e quantidade de processos;
- reconexão IPC após falha e invalidação de credenciais;
- compatibilidade de Node.js/libuv com AppContainer, incluindo o transporte Named Pipes e dependências nativas permitidas.

Os testes deverão incluir casos negativos: a operação deve falhar no Windows, não apenas retornar erro da Extension API. Resultados, versão do Windows/Node.js, perfil aplicado e evidências deverão ser registrados antes de liberar execução de extensões externas.

Esta especificação não declara o sandbox implementado. O perfil final, capabilities, quotas e compatibilidade deverão ser confirmados por prova de conceito e revisão de segurança antes da implementação de produção.


#### Prova de conceito isolada

O primeiro estágio experimental do launcher AppContainer + Job Object está em `experiments/windows-sandbox/`. Ele cria um perfil sem capacidades opcionais, inicia um executável suspenso com `STARTUPINFOEX`, associa o processo a um Job Object e verifica token/associação antes de retomar a thread. O executável padrão de smoke test é `whoami.exe`.

O PoC é independente do aplicativo MAUI e não é código de produção. A compilação e execução em Windows devem ser comprovadas pelo workflow `Windows Sandbox PoC`; a compatibilidade com Node.js/libuv, ACLs mínimas, Restricted Token, Named Pipes e os testes negativos continuam pendentes. Falha em aplicar ou verificar o isolamento deve interromper o teste, sem fallback para execução irrestrita. Consulte `experiments/windows-sandbox/README.md` para instruções, limitações e próximos estágios.

### 7.8 Modelo de ameaças e fronteiras de confiança

Os ativos, atores, fronteiras de confiança, cenários de ataque, controles e critérios de aceitação do sistema de extensões estão consolidados em [Modelo de ameaças — Sistema de extensões](SECURITY-THREAT-MODEL.md). Esse documento complementa a política de sandbox da seção 7.7 e deve ser revisado antes da implementação de produção.

## 8. Permissões e operações sensíveis

As permissões serão granulares, declaradas no manifesto e verificadas pelo Extension Manager. A extensão não pode conceder permissões a si mesma.

Níveis de acesso a projetos:

- **Leitura:** consultar informações e recursos autorizados.
- **Modificação:** criar, editar e excluir elementos por APIs controladas.
- **Avançado:** operações estruturais ou sensíveis, sempre sujeitas à política de autorização.

### 8.1 Execução de processos e CMD

Extensões não recebem acesso direto ao terminal. Solicitações de execução passam por uma API mediada pelo host.

A solicitação de autorização deve identificar:

- extensão solicitante e publicador;
- comando completo, argumentos e diretório de trabalho;
- privilégios e recursos envolvidos;
- finalidade declarada;
- consequências relevantes que o Lumenion consiga determinar.

A janela de autorização é criada pelo próprio Lumenion e não pode ser simulada ou controlada pela extensão.

Níveis de consentimento aprovados:

1. **Permitir uma vez:** uma única operação.
2. **Permitir nesta sessão:** até o encerramento da sessão atual.
3. **Sempre permitir para esta extensão:** regra persistente e específica para a capacidade, revogável nas configurações.

A permissão persistente não equivale a liberar todo o CMD. A execução deve usar argumentos estruturados sempre que possível, evitar composição insegura de shell e registrar resultado e decisão. A confirmação do usuário não transforma um comando desconhecido em comando seguro.

## 9. Recursos e limites

Decisão aprovada: limites globais e individuais, ambos configuráveis nas configurações do Lumenion.

Controles previstos:

- orçamento global de memória e CPU para extensões;
- limites individuais de memória e CPU;
- quantidade máxima de extensões ativas;
- prioridade e suspensão de extensões;
- permissões de rede e processos;
- capacidade de interromper ou encerrar uma extensão.

Limites individuais nunca poderão ultrapassar os limites globais. Valores padrão, mecanismo de medição e política exata de throttling/suspensão/encerramento ainda precisam ser especificados e testados.

Comportamento proposto diante de excesso: advertir, suspender e, se necessário, encerrar a extensão. A política deve evitar perda silenciosa de dados e preservar a estabilidade do host.

## 10. Eventos e comunicação entre extensões

O sistema terá:

- **eventos oficiais**, publicados pelo Lumenion;
- **eventos personalizados**, publicados por extensões para outras extensões.

Toda comunicação passa pelo Extension Event Broker, que valida identidade da origem e destino, permissões, schema, tamanho, frequência, compatibilidade e limites contra recursão/loops.

Eventos personalizados devem usar namespace próprio, preferencialmente identificador reverso de domínio, por exemplo `com.example.model.generated`.

Cada extensão declara eventos que pretende publicar e consumir. Publicar um evento não concede a todas as extensões acesso automático ao conteúdo; o broker aplica a política de destinatários e permissões.

## 11. Dependências e exports TypeScript

Extensões poderão declarar dependências obrigatórias e opcionais.

- Dependência obrigatória ausente ou incompatível impede a ativação da extensão dependente.
- Dependência opcional ausente desabilita apenas a funcionalidade que a utiliza.
- Dependências circulares devem ser detectadas e bloqueadas.
- O instalador/Marketplace deve resolver e apresentar dependências antes de concluir a instalação.

### 11.1 API de exports

Extensões poderão disponibilizar funções, classes e interfaces TypeScript para reutilização por outras extensões.

Visibilidade:

- **Privada:** somente a própria extensão.
- **Interna:** disponível às extensões declaradas como dependentes.
- **Pública:** descoberta por qualquer extensão instalada, sujeita às verificações e permissões.

O sistema reconhecerá `export default` como ponto de entrada/objeto principal e `export` nomeados para funções e classes específicas, conforme o contrato final do SDK.

Uma extensão não importará diretamente arquivos ou objetos internos de outra. O Extension Manager fornecerá proxies tipados e encaminhará chamadas por IPC/mensageria controlada. A interface pública deverá declarar versão e schema de argumentos e resultados.

### 11.2 Autorização de chamadas

Na primeira utilização, o Lumenion poderá solicitar autorização identificando extensão solicitante, extensão de destino e função chamada. O usuário poderá permitir uma vez, durante a sessão ou permanentemente. A autorização persistente será revogável e limitada à função/capacidade concedida.

## 12. Compatibilidade e versionamento

A API será versionada. Extensões declararão as versões de engine e API suportadas no manifesto. O Marketplace e o Extension Manager verificarão compatibilidade antes de instalar/ativar.

Decisão aprovada: compatibilidade adaptativa, com estas regras:

- **Nova classe/método:** sua ausência em extensão antiga é tolerada quando a capacidade for opcional e não for necessária ao fluxo usado.
- **Classe subdividida/removida:** se a operação depender da estrutura incompatível, desabilitar a operação afetada e avisar o usuário.
- **Renomeação:** tentar resolver por aliases e mapeamentos oficiais registrados.
- **Mudança de assinatura/parâmetros:** adaptar somente com conversão explicitamente conhecida e segura; caso contrário, sinalizar incompatibilidade.
- **Falha localizada:** desabilitar a função ou módulo incompatível, não a extensão inteira, sempre que for possível isolar o impacto.

O API Compatibility Resolver não deve adivinhar equivalências. Toda migração automática precisa ser registrada, testada e versionada. Mudanças incompatíveis devem ser documentadas.

## 13. Módulos da Extension API e entrega gradual

Decisão aprovada: implementação por fases.

### Fase 1 — fundação

- `core`
- `projects`
- `filesystem`
- `assets`
- `ui`
- `events`

### Fase 2 — ferramentas e interoperabilidade

- `editor`
- `scenes`
- `scripting`
- `extensions`

### Fase 3 — execução e integrações sensíveis

- `runtime`
- `build`
- `processes`
- `network`

A ordem é uma estratégia de entrega, não uma promessa de que todos os detalhes de cada módulo já estejam especificados. Cada módulo terá contratos, permissões, schemas, testes e documentação próprios antes de ser disponibilizado.

## 14. Itens ainda pendentes de decisão técnica

Os itens abaixo não devem ser considerados aprovados por inferência:

- protocolo específico de mensagens entre WebView2 e a camada de UI, incluindo validação de origem e schemas;
- parâmetros criptográficos, gestão de credenciais e especificação detalhada do handshake IPC;
- schema definitivo dos metadados Lumenion, mensagem de negociação de compatibilidade e política de incompatibilidade entre versões;
- formato final do manifesto e do pacote;
- algoritmo de assinatura, verificação de integridade e cadeia de confiança do Marketplace;
- valores padrão e métricas para limites de CPU/memória;
- ACLs detalhadas, associação segura do PID à instância supervisionada, proteção contra pipe hijacking e parâmetros finais do handshake IPC;
- política exata de ativação automática e callbacks de ciclo de vida;
- schemas definitivos de detalhes de erro por módulo, política de retry/backoff de chamadas de negócio, notificações e regras de correlação; o transporte IPC, seus limites iniciais, timeouts, cancelamento, filas e recuperação estão especificados na seção 7.6;
- estratégia de armazenamento de permissões e histórico/auditoria;
- prova de conceito e revisão de segurança do sandbox Windows, incluindo validação do AppContainer com Node.js/libuv/Named Pipes e execução dos testes negativos do [modelo de ameaças](SECURITY-THREAT-MODEL.md);
- política de atualização, rollback e recuperação de falhas.

## 15. Estado da especificação

As decisões registradas nas seções 2 a 13 foram discutidas e aprovadas conceitualmente. A especificação completa ainda está **em desenvolvimento** até que os itens pendentes sejam resolvidos e o documento seja revisado pelo usuário.

Nenhuma implementação de runtime, API ou Marketplace é autorizada apenas por este documento. A implementação deverá ocorrer posteriormente em branch própria, com testes e PR direcionado a `homologa`.
