# Acompanhamento — Sistema de Extensões

**Status geral:** Em desenvolvimento  
**Branch de trabalho desta etapa:** `poc/windows-appcontainer-launcher`  
**Branch de homologação:** `homologa`

Este arquivo acompanha o processo completo. Atualizar os estados durante cada etapa; não marcar uma etapa como concluída sem evidência.

## Legenda de status

- **Não iniciado:** ainda não começou.
- **Em desenvolvimento:** trabalho em andamento.
- **Concluído:** trabalho executado e evidências registradas.
- **Revisão:** aguardando validação técnica ou aprovação do usuário.

## Etapas

| Etapa | Status | Evidência / critério de saída |
|---|---|---|
| Levantamento da arquitetura atual do repositório | Concluído | Estrutura MAUI/Blazor, React/TypeScript e serviços C# examinados na análise inicial. |
| Definição da linguagem das extensões | Concluído | TypeScript compilado para JavaScript. |
| Definição dos modelos de interface | Concluído | Componentes nativos e interfaces independentes em WebView. |
| Definição da plataforma inicial | Concluído | Windows. |
| Definição da arquitetura interna | Concluído | Modelo híbrido C# Host + Rust Core, com adoção incremental de Rust. |
| Definição do Marketplace | Concluído | Desenvolver a aba existente; catálogo aberto a publicadores externos com verificação. |
| Definição de permissões e consentimento | Concluído | Autorizações uma vez, nesta sessão ou persistentes e revogáveis; operações sensíveis mediadas. |
| Definição de eventos entre extensões | Concluído | Broker central com verificação de identidade, permissões e schemas. |
| Definição de dependências e exports | Concluído | Dependências obrigatórias/opcionais e exports privados/internos/públicos via proxy controlado. |
| Definição do runtime e isolamento | Concluído | Node.js + V8; processo separado por extensão, supervisionado pelo Host C#. |
| Definição do IPC | Concluído | Windows Named Pipes + JSON-RPC 2.0; canais por extensão e mediação pelo Host C#. |
| Definição do versionamento do contrato IPC | Concluído | Opção A aprovada: JSON-RPC 2.0 permanece estável; metadados versionados do Lumenion, schemas por módulo e negociação de compatibilidade no estabelecimento do canal. |
| Definição do modelo comum de erros IPC | Concluído | Códigos JSON-RPC reservados preservados; faixa -32000 a -32099 para erros Lumenion; categorias estáveis, retryable, correlationId e details públicos validados. |
| Integração arquitetural da personalização visual por extensões | Concluído | Capacidade declarativa integrada ao módulo ui, sem runtime/IPC paralelo nem acesso irrestrito ao núcleo; contratos detalhados continuam no documento do Design System. |
| Definição do modelo de autenticação IPC | Concluído | Opção A aprovada: ACL do Windows + verificação do PID do processo supervisionado + handshake criptográfico com nonce de uso único. |
| Especificação técnica da autenticação IPC | Não iniciado | Definir algoritmos/parâmetros, gestão de credenciais, formato do handshake, ACLs, vínculo PID/instância, anti-hijacking, expiração e reconexão. |
| Especificação do envelope e negociação de contrato IPC | Não iniciado | Definir schema definitivo dos metadados, negociação de versões, incompatibilidades, erros, notificações, correlação e limites de mensagens. |
| Especificação de enquadramento e limites de mensagens IPC | Concluído | Frame com prefixo de 4 bytes big-endian, payload JSON UTF-8, teto inicial de 1 MiB e validação antes de alocação. |
| Especificação de timeouts e cancelamento IPC | Concluído | Deadline inicial de 30 s para chamadas comuns, cancelamento cooperativo por notificação e operações longas assíncronas. |
| Especificação de filas, concorrência e backpressure IPC | Concluído | Filas limitadas, limites iniciais por extensão e globais, backpressure e isolamento entre canais. |
| Especificação de reconexão e recuperação de runtimes | Concluído | Nova autenticação/negociação por sessão, sem replay automático não idempotente, reinício isolado e circuit breaker. |
| Especificação do sandbox Windows para runtimes Node.js | Concluído | Política proposta: AppContainer preferencial e obrigatório para execução não confiável, Restricted Token, Job Objects, ACLs isoladas e Node Permission Model complementar; prova de conceito e revisão de segurança pendentes. |
| Modelo de ameaças e fronteiras de confiança | Revisão | Ativos, atores, 16 cenários de ameaça, controles, riscos residuais e critérios de aceitação registrados em `SECURITY-THREAT-MODEL.md`; revisão especializada e evidências de teste pendentes. |
| Prova de conceito AppContainer + Job Object | Em desenvolvimento | PRs #21–#37 integradas. AppContainer, Job Object, Node.js 24, timer libuv, negação de enumeração de USERPROFILE e allowlist/hard link validados conforme evidências registradas. O probe manual confirmou recusa de segunda associação explícita (`ERROR_NOT_ENOUGH_QUOTA`, Win32 1816) com limite ativo 1; o CI do probe precisa de correção de quoting e nova execução. A criação automática de descendentes ainda requer investigação, pois teste anterior observou dois PIDs no Job. Reparse points, IPC, rede, Restricted Token e revisão de segurança permanecem pendentes. |
| Definição dos limites de recursos | Concluído | Limites globais e individuais configuráveis. |
| Definição de compatibilidade | Concluído | Resolver adaptativo com aliases oficiais e desativação localizada de operações incompatíveis. |
| Definição da entrega gradual da API | Concluído | Três fases de módulos registradas na especificação. |
| Especificação dos itens técnicos pendentes | Em desenvolvimento | Definir manifesto, assinatura, quotas, schemas e detalhes de segurança/robustez do IPC; validar sandbox Windows por prova de conceito. |
| Revisão integral da arquitetura pelo usuário | Não iniciado | Aprovação explícita da especificação consolidada. |
| Revisão técnica de segurança | Não iniciado | Threat model, fronteiras de confiança e testes de isolamento. |
| Implementação do SDK e contratos da Fase 1 | Não iniciado | Contratos TypeScript, schemas e testes. |
| Implementação do Extension Manager e runtime | Não iniciado | Instalação, ciclo de vida, isolamento e controle de recursos. |
| Implementação da Extension API Bridge e Event Broker | Não iniciado | IPC validado, permissões e comunicação entre extensões. |
| Integração com Marketplace existente | Não iniciado | Pesquisa, detalhes, instalação, atualização e publicação. |
| Implementação das Fases 2 e 3 | Não iniciado | Módulos adicionais conforme a ordem aprovada. |
| Testes, documentação de desenvolvedor e exemplo de extensão | Não iniciado | Testes automatizados, guias e extensão de referência. |
| Revisão final, CI e validação | Não iniciado | CI aprovado, revisão de segurança e checklist concluído. |
| PR para `homologa` | Não iniciado | PR aberto com resumo, testes, riscos e documentação. |

## Registro de trabalho

### 2026-12-01 — Primeiro estágio da prova de conceito Windows Sandbox

**Status:** Em desenvolvimento — código experimental criado; execução em Windows e validação técnica ainda pendentes.

- Inspecionada a estrutura atual do repositório: aplicativo principal .NET MAUI, mantido separado do experimento.
- Criado projeto .NET 10 independente em `experiments/windows-sandbox/`, sem referência ao projeto MAUI e sem integração ao Host.
- Implementado launcher nativo experimental que cria/recupera perfil AppContainer sem capacidades opcionais, prepara `STARTUPINFOEX`, cria processo suspenso, associa Job Object com limite de um processo e encerramento do grupo, valida `TokenIsAppContainer` e associação ao Job antes de retomar a thread.
- Adicionado smoke test padrão com `whoami.exe`, timeout e encerramento do processo em caso de falha.
- Adicionado workflow Windows para build e execução do smoke test em pull requests.
- Registradas limitações: sem Node.js/libuv, Restricted Token, Named Pipes, ACLs de runtime ou testes negativos completos.
- Não foi possível executar APIs Win32 neste ambiente de desenvolvimento; nenhum resultado de execução foi presumido. O CI Windows e a execução em máquina Windows são necessários para evidência.
- Nenhuma integração ao aplicativo principal foi realizada.


### 2026-12-01 — Versionamento do contrato IPC

**Status:** Concluído — decisão arquitetural registrada; especificação detalhada pendente.

- Aprovado JSON-RPC 2.0 com metadados versionados próprios do Lumenion.
- A versão JSON-RPC permanece independente da versão do contrato da plataforma.
- Contratos e schemas serão versionados por módulo.
- Host e runtime negociarão compatibilidade durante o estabelecimento do canal, antes das chamadas normais.
- Os nomes dos métodos não precisam incorporar a versão do módulo.
- Os exemplos registrados na arquitetura são ilustrativos; o schema definitivo, erros, notificações, correlação e limites permanecem pendentes.
- Nenhuma alteração em código de produto foi realizada.


### 2026-11-27 — Registro inicial das decisões arquiteturais

**Status:** Em desenvolvimento

- Consolidada a arquitetura híbrida C# + Rust.
- Registrado TypeScript como linguagem das extensões.
- Registrados os modelos de UI nativa e independente.
- Registrado suporte inicial exclusivo ao Windows.
- Registrados Marketplace aberto com verificação, permissões supervisionadas, eventos entre extensões, dependências e exports TypeScript.
- Registrados limites de recursos configuráveis e compatibilidade adaptativa.
- Runtime aprovado: Node.js + V8, com processo próprio por extensão e Runtime Supervisor coordenado pelo Host C#.
- A decisão substitui a proposta anterior de processo compartilhado para extensões comuns e isolamento apenas para extensões sensíveis.
- IPC aprovado: Windows Named Pipes + JSON-RPC 2.0, com canal próprio por extensão e mediação do Host C#.
- Autenticação IPC aprovada: ACL restritiva do Windows, validação do PID contra o processo Node iniciado e supervisionado pelo Runtime Supervisor, e handshake criptográfico com nonce de uso único. A autenticação do canal não substitui a autorização por operação. Algoritmos, gestão de credenciais, ACLs exatas, proteção anti-hijacking, expiração e reconexão permanecem pendentes de especificação técnica.
- WebView2 permanece separada do runtime lógico e utiliza seu próprio mecanismo de mensagens; não terá acesso direto aos pipes do runtime.
- Registrada a entrega gradual da Extension API em três fases.
- Nenhuma alteração em código de produto foi realizada nesta etapa.

## Histórico de revisão

| Data | Revisor | Resultado | Observações |
|---|---|---|---|
| Pendente | Usuário | Não iniciado | Aguardar revisão da especificação consolidada. |
| Pendente | Revisão técnica | Não iniciado | Avaliar segurança, viabilidade e compatibilidade com a arquitetura atual. |

## Regras de execução

1. Toda implementação deverá ocorrer em branch própria baseada na branch de trabalho apropriada.
2. Não implementar funcionalidades enquanto a arquitetura e os contratos relevantes não estiverem aprovados.
3. Atualizar este tracker durante o desenvolvimento, incluindo evidências e decisões.
4. Executar testes e CI antes da revisão final.
5. Abrir PR direcionado a `homologa`; não integrar diretamente nessa branch.


### 2026-12-01 — Modelo de erros IPC e integração com personalização visual

**Status:** Concluído — decisões arquiteturais comuns registradas; schemas específicos por módulo permanecem pendentes.

- Aprovado o uso dos códigos reservados JSON-RPC para erros de protocolo e da faixa -32000 a -32099 para erros definidos pelo Lumenion.
- Registradas categorias estáveis para autenticação, permissão, compatibilidade, recursos, execução, extensão e falhas internas.
- Padronizados category, retryable, correlationId e details com schema público e limitado.
- Stack traces, segredos e detalhes internos permanecem nos logs protegidos do Host.
- Integrada à arquitetura geral a proposta de personalização visual por extensões do PR #14, vinculando-a ao módulo ui e mantendo a contribuição declarativa, validada e sujeita à escolha do usuário.
- Esclarecido que personalização visual não significa acesso para reescrever o núcleo ou alterar livremente a lógica interna da engine.
- PR #14 (docs/design-system-extension-theming) verificado como merged em homologa; seu conteúdo continua sendo uma proposta/documentação, sem implementação de temas ou runtime.
- Nenhuma alteração em código de produto foi realizada nesta etapa.


### 2026-12-01 — Robustez, limites e recuperação do IPC

**Status:** Concluído — padrões arquiteturais iniciais registrados; calibração e validação prática pendentes.

- Definido enquadramento de mensagens em Named Pipes byte mode com prefixo de 4 bytes big-endian e payload JSON UTF-8.
- Definido limite inicial de 1 MiB por frame, com validação do tamanho antes de alocação e limites menores por método quando necessário.
- Definidos deadlines por chamada, timeout padrão inicial de 30 segundos para operações comuns e cancelamento cooperativo via notificação lumenion.cancelRequest.
- Definido uso de operações assíncronas para trabalhos longos, evitando chamadas IPC abertas indefinidamente.
- Definidas filas limitadas, concorrência inicial de 64 chamadas simultâneas, fila de 256 mensagens e orçamento de 4 MiB por extensão, sujeitos a testes e ajuste.
- Definido backpressure com rejeição controlada ao exceder quotas, evitando crescimento ilimitado de memória.
- Definida reconexão como nova sessão completa, exigindo ACL, validação do processo, handshake e negociação de contrato.
- Definida política inicial de recuperação com backoff exponencial e jitter, limite de tentativas e circuit breaker; operações não idempotentes não serão retransmitidas automaticamente.
- Nenhuma alteração em código de produto foi realizada nesta etapa.


### 2026-12-01 — Modelo de ameaças e fronteiras de confiança

**Status:** Revisão — modelo inicial documentado; revisão especializada e prova de conceito pendentes.

- Identificados os ativos críticos: projetos, credenciais, Host, IPC, dados de extensão, integridade de pacotes e disponibilidade.
- Definidos atores e pressupostos de confiança, incluindo extensões maliciosas/comprometidas, dependências, entradas hostis e limites do modelo contra administrador local/kernel comprometido.
- Registradas as fronteiras entre UI confiável, Host/Runtime Supervisor, Extension API Bridge, processos Node, WebView2 e recursos do Windows.
- Catalogados 16 cenários de ameaça com controles obrigatórios e evidências de validação.
- Reforçada a separação entre consentimento da Extension API e enforcement obrigatório do sandbox do Windows.
- Definidos critérios de aceitação para a prova de conceito, testes negativos, fuzzing, carga e revisão especializada.
- Referências oficiais consultadas: Microsoft Learn (AppContainer e Job Objects) e documentação de segurança do Node.js.
- Nenhuma alteração em código de produto foi realizada.

### 2026-12-01 — Política de sandbox e isolamento de processos Windows

**Status:** Concluído — política arquitetural inicial documentada; prova de conceito, compatibilidade e revisão de segurança pendentes.

- Definido AppContainer como fronteira preferencial e obrigatória para execução de extensões não confiáveis, com falha fechada se não puder ser aplicado.
- Definido uso complementar de Restricted Tokens para redução de privilégios e Job Objects para limites e ciclo de vida do grupo de processos.
- Definidas ACLs isoladas, pacote somente leitura, diretório gravável privado e acesso a projetos mediado pelo Host.
- Registrado o Node.js Permission Model como defesa adicional, nunca como sandbox de segurança contra código malicioso.
- Definido bloqueio de rede, processos filhos, native addons, FFI, WASI, Inspector e dispositivos por padrão; capabilities exigem concessão específica e enforcement verificável pelo Windows.
- Definida ordem de inicialização com processo suspenso, associação ao Job Object antes da execução, handles IPC mínimos e validação do sandbox antes do handshake.
- Registrado risco de compatibilidade AppContainer/Node.js/libuv/Named Pipes e exigência de prova de conceito sem fallback silencioso para execução não isolada.
- Listados testes negativos de arquivos, credenciais, rede, processos, pipes, recursos e recuperação.
- Nenhuma alteração em código de produto foi realizada.


### 2026-12-01 — Diagnóstico de falha no launcher AppContainer

**Status:** Em desenvolvimento — falha reproduzida em máquina Windows; correção funcional ainda não comprovada.

- Recebido resultado manual: `POC_FAILED: Win32Exception: A área de dados transferida para uma chamada do sistema é muito pequena.`
- A mensagem corresponde ao Win32 `ERROR_INSUFFICIENT_BUFFER (122)`; isoladamente, não identifica a API responsável.
- Adicionada identificação da etapa atual em cada chamada Win32 relevante e impressão do código nativo decimal/hexadecimal.
- README atualizado para solicitar a linha diagnóstica completa na próxima execução.
- Não foi presumida a causa nem alterada a política de segurança para contornar a falha.
- Próxima ação: executar novamente em Windows, identificar a API exata e corrigir a assinatura/estrutura/parâmetro correspondente antes de continuar os testes de sandbox.


### 2026-12-01 — Correção do tamanho de STARTUPINFOEX attribute list

**Status:** Em desenvolvimento — correção implementada em branch própria; CI e repetição do teste Windows pendentes.

- A execução manual identificou `InitializeProcThreadAttributeList-initialize` como origem de `ERROR_INSUFFICIENT_BUFFER (122)`.
- Causa: a assinatura P/Invoke usava `out nuint size`; na segunda chamada, `out _` não preservava o tamanho obtido na consulta inicial.
- Alterada a assinatura para `ref nuint size`, mantendo o mesmo valor entre a consulta inicial e a inicialização efetiva.
- A consulta inicial agora valida explicitamente o comportamento esperado: retorno `false`, erro Win32 122 e tamanho diferente de zero.
- Nenhum fallback fora do AppContainer ou ampliação de permissões foi introduzido.
- Próxima validação: CI Windows e execução manual completa, incluindo criação do processo, associação ao Job Object e verificação do token AppContainer.

### 2026-12-01 — Validação do processo filho e ajuste do smoke test

**Status:** Em desenvolvimento — AppContainer e Job Object comprovados na execução manual; código de saída do executável de teste ainda em investigação.

- Execução manual após a correção do InitializeProcThreadAttributeList confirmou APP_CONTAINER_VERIFIED=true, JOB_OBJECT_VERIFIED=true e OPTIONAL_CAPABILITIES=0.
- O processo foi criado no AppContainer e associado ao Job Object antes de retomar a thread.
- O executável padrão whoami.exe terminou com código 1 porque o smoke test passava /all, que solicita enumeração ampliada de informações do token. Esse resultado não invalida as duas verificações anteriores, mas também não comprova execução bem-sucedida.
- Ajustado o smoke test padrão para executar whoami.exe sem argumentos, reduzindo o escopo da operação testada.
- Nenhuma capability, ACL ou permissão adicional foi concedida. Não foi adicionado fallback fora do AppContainer.
- Próxima validação: CI Windows e nova execução manual. Se o processo sem argumentos também retornar código diferente de zero, capturar stdout/stderr e o erro do executável antes de alterar a política do sandbox.
- Node.js, Restricted Token, IPC e testes negativos permanecem não implementados.


### 2026-12-01 — Preparação do teste de inicialização do Node.js no AppContainer

**Status:** Em desenvolvimento — teste automatizado preparado; execução do CI Windows e validação local pendentes.

- PR #22 foi verificada como integrada à branch homologa.
- Mantido o launcher experimental como fronteira de teste: processo suspenso, associação ao Job Object e verificação do token AppContainer antes da retomada.
- Adicionado ao job Windows do CI o setup do Node.js 24 e uma segunda execução do launcher usando o caminho real de node.exe com o argumento --version.
- Documentado o comando equivalente para execução local e os critérios de sucesso.
- O teste valida somente o carregamento/inicialização básica do runtime Node.js sem capabilities opcionais; não comprova ainda libuv em cenários de filesystem, IPC, rede ou processos descendentes.
- Nenhuma ACL ou capability foi ampliada e nenhuma integração ao aplicativo principal foi realizada.
- Próximas validações: CI Windows; execução local em Windows; se houver falha de acesso ao executável ou DLL, identificar ACL mínima necessária sem conceder acesso geral ao perfil do usuário.


### 2026-12-01 — Teste inicial do event loop Node.js/libuv

**Status:** Em desenvolvimento — teste de timer preparado em branch própria; CI e execução Windows pendentes.

- Recebida evidência manual do usuário para Node.js 24 executado pelo launcher: `APP_CONTAINER_VERIFIED=true`, `JOB_OBJECT_VERIFIED=true`, `OPTIONAL_CAPABILITIES=0` e `CHILD_EXIT_CODE=0`.
- Confirmado que a PR #23 foi integrada em `homologa` e que o workflow associado terminou com sucesso.
- Adicionado teste automatizado com `node.exe -e "setTimeout(() => process.exit(0), 10)"`, exercitando o event loop temporizado do libuv sem conceder permissões adicionais.
- Corrigida a composição da linha de comando para preservar argumentos individuais com quoting compatível com as regras do Windows; isso permite transmitir o código JavaScript como um único argumento.
- O CI executa separadamente o smoke test padrão, a inicialização do Node.js e o timer do libuv.
- Não foram adicionadas capabilities, ACLs, acesso de filesystem, rede ou IPC.
- Limites restantes: o timer não comprova filesystem, IPC, rede, processos descendentes, native addons ou o comportamento completo do libuv.
- Próxima validação: CI Windows e repetição manual do timer no AppContainer. Depois, planejar um diretório de teste com ACL explícita e mínima para validar leitura/escrita sem expor o perfil do usuário.


### 2026-12-01 — Teste negativo de acesso ao perfil do usuário

**Status:** Em desenvolvimento — teste automatizado preparado em branch própria; CI e execução manual Windows pendentes.

- Recebida confirmação do usuário de que o teste de timer do Node.js/libuv passou.
- PR #24 verificada como integrada em `homologa`; workflows associados terminaram com sucesso.
- Adicionado teste Node.js que tenta enumerar o diretório indicado por `USERPROFILE` dentro do AppContainer.
- O teste considera sucesso somente quando o Windows nega a enumeração com `EACCES` ou `EPERM`; listagem permitida ou erro inesperado gera código de saída diferente de zero.
- O teste não lê nem modifica arquivos pessoais e não concede ACLs ou capabilities adicionais.
- README documenta objetivo, comando manual, códigos de saída e limite da evidência.
- Esta validação cobre somente a enumeração da raiz do perfil; não comprova isolamento completo de todos os caminhos, arquivos, links simbólicos ou recursos.
- Próxima validação: CI Windows e execução manual. Após confirmação, criar diretório temporário de teste com ACL explícita e mínima para testar leitura/escrita autorizada somente nesse diretório.


### 2026-12-01 — Allowlist explícita de filesystem no AppContainer

**Status:** Concluído — PR #26 integrada em `homologa`; teste manual do usuário e job Windows do CI aprovados.

- PR #25 foi verificada como merged em `homologa`; o workflow Continuous Integration associado ao head SHA terminou com sucesso.
- A execução manual do usuário confirmou sucesso no teste negativo de enumeração do diretório raiz do perfil do usuário.
- Adicionado helper isolado `SandboxTestDirectory`, que cria uma raiz temporária exclusiva e configura DACLs protegidas por SDDL.
- O SID do AppContainer recebe somente `FILE_TRAVERSE` no diretório-pai e direitos Modify no subdiretório `allowed`; não recebe permissão de listar o pai.
- O usuário host e SYSTEM mantêm controle total somente para permitir criação e limpeza do diretório de teste.
- Adicionado modo de execução `--filesystem-allowlist` ao launcher experimental; nenhum comportamento padrão do smoke test foi alterado.
- O teste Node.js cria, lê e enumera um arquivo dentro do diretório autorizado e exige negação ao enumerar o pai ou gravar fora da allowlist.
- O diretório temporário é removido pelo host após o encerramento do processo. A limpeza é executada também no caminho de falha.
- CI Windows e README receberam o teste e instruções de repetição manual.
- Nenhuma integração ao aplicativo principal, capability opcional ou acesso geral ao perfil foi introduzido.
- Limites: a evidência cobre apenas os caminhos e operações exercitados; reparse points, hard links, outros caminhos, APIs nativas, rede, IPC e processos descendentes permanecem fora do escopo.
- Próxima validação: compilar e executar em Windows via CI e máquina local. Se houver falha de acesso, revisar o código Win32/ACL específico sem ampliar permissões de forma genérica.


### 2026-12-01 — Teste negativo de hard link fora da allowlist

**Status:** Em desenvolvimento — fixture e teste automatizado preparados em branch própria; CI Windows e execução manual pendentes.

- PR #26 foi verificada como merged em `homologa`.
- O usuário confirmou sucesso na execução manual do teste de allowlist explícita.
- O job Windows do workflow Continuous Integration da PR #26 concluiu com sucesso, incluindo build do PoC, smoke test AppContainer/Job Object, inicialização Node.js, timer libuv, negação de enumeração de USERPROFILE e teste de allowlist.
- Os workflows completos Continuous Integration (run #32) e Backend .NET MAUI (run #22) foram posteriormente verificados como concluídos com sucesso.
- A nova etapa prepara um arquivo protegido no diretório-pai e um hard link para esse arquivo dentro de `allowed`.
- O Node.js deve falhar ao ler o hard link com `EACCES` ou `EPERM`, mesmo estando o nome do hard link dentro do diretório autorizado.
- O fixture é criado pelo host no mesmo volume e não altera a DACL do arquivo de origem para conceder acesso ao AppContainer.
- Nenhuma capability opcional ou integração ao produto principal foi adicionada.
- Limites: o teste não cobre symbolic links, junctions, mount points, todos os reparse points, IPC, rede ou processos descendentes.
- Próxima validação: build e execução no runner Windows e repetição manual. Se a criação do hard link falhar, investigar a causa nativa sem ignorar o teste nem ampliar permissões.


### 2026-12-01 — Diagnóstico do erro de criação de processo descendente

**Status:** Em desenvolvimento — primeira tentativa falhou localmente e no CI Windows; diagnóstico do código Node.js pendente.

- O teste inicial de `child_process.spawn` terminou com código 2, indicando evento `error` com `error.code` diferente de `EACCES`, `EPERM` e `EAGAIN`.
- O CI Windows também falhou na etapa de criação de processo descendente; os testes anteriores do mesmo job passaram.
- O resultado não é considerado evidência suficiente de bloqueio esperado; não ampliar permissões nem alterar o Job Object por suposição.
- Adicionado diagnóstico que converte `error.code` em exit codes distintos, permitindo observar o mapeamento sem depender de stdout/stderr do processo isolado.
- Próxima ação: executar o diagnóstico em Windows, identificar o código real e revisar o comportamento Win32/libuv antes de decidir o critério de aprovação.


### 2026-12-01 — Diagnóstico da vida útil de processos descendentes no Job Object

**Status:** Em desenvolvimento — diagnóstico atualizado em branch própria; CI e execução manual aguardando interpretação do status de saída do processo filho.

- PR #28 e PR #29 foram verificadas como integradas em `homologa`; PR #29 tem merge commit `1398f3ed3642e13a9090b0db87e1e6d3d98da90d`.
- O CI da PR #29 registrou `CHILD_EXIT_CODE=1` no teste descendente. O script anterior chamava `child.kill()` imediatamente no evento `spawn`; portanto, esse código só comprovava que a chamada de criação retornou um processo, não que o filho permaneceu ativo nem que escapou do Job Object.
- A execução manual do usuário retornou `CHILD_EXIT_CODE=15`, correspondente a `ENOENT` no mapeamento do Node.js. Esse resultado permanece inconclusivo e requer repetição com caminho de Node explicitamente definido e diagnóstico de erro ampliado.
- A documentação oficial da Microsoft confirma que processos filhos criados por membros de um Job Object são associados ao mesmo Job por padrão, salvo breakaway, e que exceder o limite de processos ativos causa encerramento do processo e falha de associação.
- Atualizado o teste para manter o processo descendente ativo por cinco segundos e aguardar seu evento `exit`, sem encerrá-lo artificialmente no evento `spawn`.
- O teste codifica o resultado do filho no exit code do processo Node principal para permitir diagnóstico pelo launcher, que ainda não redireciona stdout/stderr.
- Nenhuma capability, ACL, permissão ou limite de Job Object foi alterado.
- Nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: executar o novo teste no CI Windows e localmente; identificar o código de saída real do descendente antes de definir o critério final de aprovação.


### 2026-12-01 — Telemetria de processos ativos no Job Object

**Status:** Em desenvolvimento — consulta de accounting adicionada em branch própria; CI Windows e repetição manual pendentes.

- PR #30 foi integrada à `homologa` (merge commit `5d1ca5ceba2c87b8aa9652c46d3f0644178115aa`).
- O CI Windows da PR #30 confirmou que o processo descendente permaneceu ativo por cinco segundos e terminou voluntariamente com código 42; o processo Node.js principal reportou exit code 1. Portanto, o teste ainda não demonstra bloqueio de descendentes.
- A execução manual do usuário reportou `CHILD_EXIT_CODE=15`, correspondente a `ENOENT` no mapeamento do Node.js; isso não comprova bloqueio pelo Job Object e pode refletir indisponibilidade/acesso ao executável no ambiente AppContainer.
- Adicionada consulta periódica `QueryInformationJobObject(JobObjectBasicAccountingInformation)` durante a execução do processo principal.
- O launcher agora registra `JOB_ACTIVE_PROCESSES_MAX` e `JOB_TOTAL_TERMINATED_PROCESSES` para distinguir descendentes contabilizados no Job de processos encerrados por limite.
- Nenhuma ACL, capability, permissão ou limite foi alterado.
- Nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: CI Windows e execução manual; correlacionar contagem ativa, contador de processos terminados e exit code do filho antes de ajustar a política do Job Object.


### 2026-12-01 — Leitura de volta da configuração efetiva do Job Object

**Status:** Em desenvolvimento — instrumentação adicional em branch própria; CI e execução manual pendentes.

- PR #31 foi integrada à `homologa` (merge commit `91e0b4ba864df7ed7a878380a997a87aaba39403`).
- Nas execuções local e CI enviadas pelo usuário, `JOB_ACTIVE_PROCESSES_MAX=0` e `JOB_TOTAL_TERMINATED_PROCESSES=0`, apesar de o processo principal ter sido associado ao Job Object e executado.
- O resultado local `CHILD_EXIT_CODE=15` permanece correspondente a `ENOENT`; o resultado CI `CHILD_EXIT_CODE=1` indica que o evento `spawn` ocorreu, mas não comprova sozinho a duração/terminação do filho.
- Como a contagem ativa também deveria observar o processo principal associado, os valores zerados tornam a própria telemetria inconclusiva. Não devem ser interpretados como prova de que o descendente escapou do Job.
- Adicionada leitura de volta de `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` para verificar o limite ativo e as flags realmente aplicadas.
- Adicionados contadores `TotalProcesses`, `ActiveProcesses` e `TotalTerminatedProcesses` imediatamente após a associação do processo e antes de `ResumeThread`.
- O máximo observado agora parte dos contadores iniciais, evitando descartar a observação feita antes da retomada.
- Nenhuma ACL, capability, permissão ou limite foi alterado; nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: CI Windows e execução manual. Primeiro confirmar accounting inicial do processo principal e readback do limite 1; somente depois retomar a investigação do processo descendente.


### 2026-12-01 — Contagem cumulativa de processos associados ao Job Object

**Status:** Em desenvolvimento — instrumentação cumulativa em branch própria; CI Windows e execução manual pendentes.

- A execução manual do usuário com `whoami.exe` como descendente terminou com `CHILD_EXIT_CODE=1`, que neste script significa que o evento `exit` recebeu código 0: o filho foi criado e executou normalmente.
- A mesma execução confirmou limite efetivo 1, flags `0x00002008` e accounting inicial do processo principal igual a 1 ativo.
- O resultado demonstra que a política atual ainda não impediu a execução do descendente; não determina, sozinho, se o filho foi associado ao Job.
- A amostragem de `ActiveProcesses` em intervalos de 100 ms pode perder um processo de vida curta como `whoami.exe`.
- Adicionados `JOB_TOTAL_PROCESSES_MAX`, `JOB_TOTAL_PROCESSES_FINAL` e `JOB_ACTIVE_PROCESSES_FINAL` para observar a contagem cumulativa e o estado final do Job.
- `TotalProcesses` permitirá distinguir um filho contabilizado no Job de um filho que executou sem integrar a contagem desse Job, mesmo que sua vida útil seja menor que o intervalo de amostragem.
- Nenhuma flag, limite, ACL, capability ou permissão foi alterada. Nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: CI Windows e repetição manual do teste com `whoami.exe`; interpretar o total cumulativo antes de qualquer alteração da política de Job.


### 2026-12-01 — Revisão da interpretação do accounting do Job Object

**Status:** Revisão — evidência manual recebida; associação efetiva do descendente e enforcement do limite ainda não determinados.

- A execução manual com `whoami.exe` apresentou `JOB_TOTAL_PROCESSES_MAX=2` e `JOB_TOTAL_PROCESSES_FINAL=2`, com limite efetivo 1 e flags `0x00002008`.
- O filho terminou normalmente: o script converteu o evento `exit` com código 0 em `CHILD_EXIT_CODE=1` do Node.js principal.
- A documentação oficial Microsoft esclarece que `TotalProcesses` também é incrementado quando a associação falha por violação de limite; portanto, o valor 2 não prova sozinho associação efetiva do filho.
- `ActiveProcesses` pode ser temporariamente incrementado durante uma tentativa recusada e a amostragem de 100 ms pode não capturar esse pico.
- `TotalTerminatedProcesses` conta somente processos encerrados por violação de limite, não todas as saídas normais. O valor 0 não deve ser interpretado como ausência de término normal.
- A combinação atual confirma execução do filho e uma segunda tentativa/associação contabilizada, mas não permite concluir se o Job aceitou ou recusou a associação nem se o limite foi efetivamente aplicado à criação descendente.
- Corrigida a documentação para remover a interpretação excessiva de `TotalProcesses >= 2` como prova de associação aceita.
- Próxima validação: manter o descendente ativo por vários segundos e consultar a lista de PIDs do Job (`JobObjectBasicProcessIdList`) enquanto ele estiver ativo, correlacionando com o resultado de criação e o accounting.
- Nenhuma flag, limite, ACL, capability ou permissão foi alterada.

**Referência técnica:** Microsoft Learn, `JOBOBJECT_BASIC_ACCOUNTING_INFORMATION` e `JOBOBJECT_BASIC_LIMIT_INFORMATION`.


### 2026-12-01 — Observação da lista de PIDs do Job Object

**Status:** Em desenvolvimento — consulta de PIDs implementada em branch própria; CI Windows e execução manual pendentes.

- PR #33 e PR #34 foram verificadas como integradas em `homologa`; a interpretação do accounting foi corrigida antes desta etapa.
- A execução manual anterior comprovou que `whoami.exe` terminou normalmente, mas `TotalProcesses=2` não distingue sozinho associação aceita de tentativa recusada por limite.
- Adicionada consulta `QueryInformationJobObject(JobObjectBasicProcessIdList)`, classe 3, com buffer dimensionado dinamicamente e tratamento de `ERROR_INSUFFICIENT_BUFFER`.
- O launcher consulta a lista de PIDs a cada 50 ms durante a vida do processo principal e registra maior quantidade, união dos PIDs observados, presença de PID descendente e lista final.
- O teste Windows do CI mantém um Node.js descendente por até cinco segundos. O script pai termina com código 0 em ambos os eventos `error` e `exit`, tornando a etapa observacional; o diagnóstico vem dos PIDs e accounting impressos pelo launcher.
- Nenhuma flag, limite, ACL, capability ou permissão foi alterada.
- Nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: CI Windows e execução manual do teste de descendente. Correlacionar `JOB_DESCENDANT_PID_OBSERVED`, `JOB_PROCESS_IDS_SEEN`, `JOB_ACTIVE_PROCESSES_MAX` e `JOB_TOTAL_TERMINATED_PROCESSES`.


### 2026-12-01 — Resultado da validação de associação de descendentes ao Job Object

**Status:** Revisão — PR #35 integrada; evidências manual e CI confirmam associação do descendente, mas também demonstram que o limite ativo 1 não está impedindo sua execução.

- PR #35 foi integrada à `homologa` (merge commit `6d236ba7475ddb8dad68fe765d488ab071379825`).
- Na execução manual do usuário, `JOB_DESCENDANT_PID_OBSERVED=true`, com dois PIDs distintos em `JOB_PROCESS_IDS_SEEN`; portanto, o processo descendente foi observado na lista de membros do Job enquanto o processo principal ainda estava ativo.
- A execução manual registrou `JOB_ACTIVE_PROCESS_LIMIT_EFFECTIVE=1`, flags `0x00002008`, `JOB_ACTIVE_PROCESSES_MAX=2` e `JOB_PROCESS_IDS_MAX_COUNT=2`. O limite configurado e lido de volta não impediu que dois processos fossem observados simultaneamente.
- O teste manual terminou com `CHILD_EXIT_CODE=0` e `JOB_TOTAL_TERMINATED_PROCESSES=0`; o descendente completou normalmente e não houve término por violação contabilizado.
- O CI Windows da PR #35 reproduziu a observação de dois PIDs e `JOB_DESCENDANT_PID_OBSERVED=true`; a execução terminou com `CHILD_EXIT_CODE=1` no processo Node principal. O script não expõe o código/sinal de saída do descendente, portanto esse resultado não permite afirmar como o filho terminou.
- Em uma execução anterior do mesmo job de CI, o máximo observado foi 1 e nenhum PID descendente foi visto; nas execuções seguintes, inclusive a etapa final de descendente, foram observados dois PIDs. O resultado precisa ser correlacionado com o ciclo de vida e o método de criação do processo.
- A evidência agora confirma associação efetiva do descendente ao Job Object, mas não confirma enforcement do limite ativo 1. Não alterar permissões, ACLs, capabilities ou flags até isolar a causa.
- Próxima etapa: criar um teste nativo controlado que tente associar explicitamente um segundo processo suspenso ao Job após o processo principal já ocupar o único slot. Registrar retorno e erro Win32 de `AssignProcessToJobObject`, consultar a lista de PIDs antes/depois e comparar com a criação automática de descendentes via Node/libuv. Isso separa a aplicação do limite na associação explícita da herança automática no processo filho.
- Nenhuma integração ao aplicativo principal foi realizada.


### 2026-12-01 — Diagnóstico de associação explícita sob limite ativo 1

**Status:** Em desenvolvimento — teste nativo adicionado em branch própria; CI Windows e execução manual pendentes.

- A validação anterior observou o PID de um descendente Node na lista do Job Object, embora o limite efetivo lido de volta fosse 1. A causa ainda não foi isolada.
- Adicionado o modo `--job-assignment-probe`: com o processo principal suspenso e já associado ao Job, cria um segundo processo com o mesmo atributo AppContainer, também suspenso e inicialmente fora do Job.
- O launcher tenta associar explicitamente o segundo processo ao mesmo Job usando `AssignProcessToJobObject`, captura o erro Win32 imediatamente em caso de falha, verifica `IsProcessInJob` e consulta a lista de PIDs.
- O segundo processo nunca é retomado; o launcher o encerra antes de retomar o processo principal. O teste não aumenta limites, capabilities, ACLs ou permissões.
- A saída distingue sucesso da chamada, código Win32, membership por `IsProcessInJob` e presença do PID na lista.
- O CI Windows executa o probe e exige que a segunda associação seja recusada; também exige que o segundo processo não apareça como membro.
- Nenhuma integração ao aplicativo principal foi realizada.
- Próxima validação: CI Windows e execução manual no Windows do usuário; comparar a associação explícita com a criação automática de descendentes via Node/libuv.

### 2026-12-01 — Resultado manual do limite de associação do Job Object

**Status:** Revisão — associação explícita recusada corretamente em execução manual; CI Windows requer correção do comando PowerShell.

- PR #37 foi integrada à `homologa` (merge commit `41f710f9ab2166e1fc4b6c02af30d5104cfd364a`).
- A execução manual confirmou `JOB_ACTIVE_PROCESS_LIMIT_EFFECTIVE=1` e flags `0x00002008` (limite de processos ativos + encerramento ao fechar o Job).
- Com o processo principal já ocupando o único slot, `AssignProcessToJobObject` recusou a associação explícita do segundo processo: `JOB_SECOND_ASSIGNMENT_SUCCEEDED=false`, `JOB_SECOND_ASSIGNMENT_WIN32_ERROR=1816` (`ERROR_NOT_ENOUGH_QUOTA`), `JOB_SECOND_PROCESS_IN_JOB=false` e `JOB_SECOND_PID_IN_JOB_LIST=false`.
- `JOB_PROCESS_IDS_MAX_COUNT=1` e `JOB_PROCESS_IDS_SEEN` continha somente o PID principal durante o probe. Isso confirma o enforcement do limite na associação explícita, sem alterar o limite ou conceder permissões.
- `JOB_SECOND_PROCESS_EXIT_CODE=0` é resultado da limpeza controlada: o probe encerra o segundo processo suspenso com `TerminateProcess(..., 0)`; não significa que ele foi retomado ou executou o comando.
- O CI da PR #37 compilou o experimento e passou pelos smoke tests AppContainer/Job, Node.js/libuv e pelos jobs de frontend/backend. A etapa do probe não chegou a executar: o PowerShell passou aspas literais no caminho do Node, e o launcher reportou executável inexistente. Portanto, o workflow não validou o comportamento do probe.
- Próxima correção: construir os argumentos como array PowerShell e invocar `dotnet run` com splatting, evitando quoting manual do caminho. Reexecutar CI e confirmar o mesmo erro 1816 no runner.
- A validação explícita não resolve a discrepância do teste anterior de criação automática de descendentes via Node/libuv, que observou dois PIDs no Job com limite reportado como 1. Manter esse caso aberto para investigação separada.
- Nenhuma ACL, capability, permissão, limite ou flag foi alterada; nenhuma integração ao aplicativo principal foi realizada.
