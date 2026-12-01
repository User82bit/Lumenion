# TODO — ciclo de vida e configurações de projetos

**Branch de documentação:** `docs/project-configuration-architecture`  
**PR de destino:** `homologa`  
**Estado geral:** Em desenvolvimento  
**Documento relacionado:** [Arquitetura de criação, configuração e ciclo de vida de projetos](../architecture/project-configuration-architecture.md)

## Legenda de status

- **Não iniciada:** trabalho ainda não começou.
- **Em desenvolvimento:** trabalho em andamento.
- **Concluída:** implementação e testes da etapa foram finalizados.
- **Revisão:** aguardando revisão técnica/homologação ou correções após revisão.

> Atualizar este arquivo durante todo o processo. Cada etapa deve registrar decisões, alterações, testes, evidências, pendências e PRs. Não marcar como concluída apenas porque a documentação foi escrita.

## 1. Documentação e decisões arquiteturais

| Etapa | Status | Entregável / critério |
|---|---|---|
| Registrar problemas do fluxo atual | Concluída | Diagnóstico inicial documentado com base nos arquivos inspecionados |
| Definir responsabilidades do Project Creator, Project Core e dois editores | Concluída | Arquitetura documentada |
| Registrar regra de dimensão imutável | Concluída | Regra arquitetural documentada |
| Definir categorias e níveis simplificado/avançado | Concluída | Organização inicial documentada |
| Definir templates iniciais | Concluída | Presets propostos documentados |
| Definir contrato definitivo do ProjectManifest | Em desenvolvimento | Campos, tipos, validações, defaults, unidades e versionamento aprovados |
| Definir contrato de eventos e sincronização | Não iniciada | Eventos, payloads, ordenação e consistência especificados |
| Definir política de aplicação das configurações | Não iniciada | Política por campo: imediata, reinício de subsistema, reabertura ou somente criação |
| Definir contrato versionado do pacote .light | Não iniciada | Cabeçalho, manifesto, conteúdo, integridade e compatibilidade especificados |
| Revisar arquitetura com o usuário | Revisão | Decisões pendentes resolvidas antes do início do código |

## 2. Fundação: manifesto e Project Core

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Criar tipos e schema versionado do manifesto | Em desenvolvimento | Tipos e validação centralizados, sem dependência da UI |
| Criar serviço Project Core | Em desenvolvimento | API única para carregar, consultar, validar e atualizar projetos |
| Implementar validação de dimensão imutável | Em desenvolvimento | Tentativas de alteração são rejeitadas no Core |
| Implementar validação de configurações | Não iniciada | Tipos, limites, dependências e campos por dimensão validados |
| Implementar eventos do ciclo de vida | Em desenvolvimento | Eventos documentados e testados |
| Implementar política de atualização concorrente | Não iniciada | Evita estado divergente ou sobrescrita silenciosa |
| Criar testes unitários do manifesto/Core | Não iniciada | Cobertura de validação, imutabilidade e migrações |

## 3. Persistência e migração

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Auditar bridge C#/MAUI e operações de diretório/arquivo | Concluída | Fluxos atuais e limitações registrados |
| Definir estrutura física oficial do projeto | Em desenvolvimento | Layout e política de caminhos aprovados |
| Persistir manifesto no diretório do projeto | Em desenvolvimento | Leitura/gravação durável e validada |
| Persistir assets com IDs e caminhos estáveis | Não iniciada | Sem dependência de URL blob temporária |
| Manter índice/cache local reconstruível | Não iniciada | localStorage não é fonte de verdade |
| Migrar projetos legados | Não iniciada | Projetos existentes abrem sem perda de dados |
| Implementar gravação segura/recuperação de falhas | Em desenvolvimento | Falhas não deixam manifesto parcialmente gravado |
| Testar persistência e migração | Não iniciada | Testes automatizados e cenários reais aprovados |

## 4. Criação e editor de configurações

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Expandir criação com categorias completas aprovadas | Em desenvolvimento | Campos definidos no contrato podem ser configurados |
| Implementar modo simplificado | Em desenvolvimento | Exibe opções essenciais sem duplicar modelo |
| Implementar modo avançado | Em desenvolvimento | Expõe parâmetros avançados suportados |
| Implementar seleção de templates | Em desenvolvimento | Template preenche presets coerentes com dimensão |
| Tornar dimensão fixa após criação | Em desenvolvimento | Campo exibido como somente leitura em edição |
| Fazer Settings Editor consumir Project Core | Em desenvolvimento | Não mantém cópia independente da configuração |
| Implementar validação e feedback de campos | Em desenvolvimento | Erros e limites comunicados na interface |
| Testar criação, edição e reabertura | Não iniciada | Dados persistem e reabrem corretamente |

## 5. Integração do Game Editor

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Definir contrato de contexto consumido pelo Game Editor | Não iniciada | Contexto completo tipado e documentado |
| Carregar contexto via Project Core | Em desenvolvimento | Editor não depende de objeto parcial do localStorage |
| Disponibilizar dimensão/template/linguagem aos subsistemas | Não iniciada | Subsistemas consultam fonte central |
| Sincronizar alterações relevantes | Não iniciada | Atualizações chegam aos consumidores corretos |
| Aplicar política de reinicialização | Não iniciada | Configurações são aplicadas conforme contrato |
| Testar abertura com projetos 2D e 3D | Não iniciada | Fluxos coerentes sem possibilidade de conversão acidental |

## 6. Pacote .light: exportação e importação

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Especificar versão do pacote e manifesto embarcado | Não iniciada | Contratos independentes e compatíveis |
| Exportar manifesto completo | Não iniciada | Nenhuma configuração persistente é omitida |
| Exportar cenas, hierarquias e transformações | Não iniciada | Estrutura do projeto preservada |
| Exportar scripts reais | Não iniciada | Sem scripts placeholder |
| Empacotar assets reais | Não iniciada | Recursos necessários acompanham o projeto |
| Exportar referências de extensões | Não iniciada | IDs e versões/dependências declarados |
| Validar integridade e caminhos | Não iniciada | Pacotes inválidos/inseguros são rejeitados |
| Implementar importação e migrações | Não iniciada | Projeto é restaurado integralmente |
| Tratar extensões ausentes/incompatíveis | Não iniciada | Usuário informado; nada executado automaticamente |
| Testar round-trip exportar/importar | Não iniciada | Projeto reimportado equivale ao original |

## 7. API de extensões e permissões

| Etapa | Status | Critério de conclusão |
|---|---|---|
| Definir API oficial de leitura do projeto | Não iniciada | Extensões consultam manifesto via Core |
| Definir API de alteração de configurações | Não iniciada | Operações validadas e autorizadas |
| Proteger dimensão na API | Não iniciada | Nenhuma extensão consegue alterá-la |
| Integrar níveis de permissão e confirmação | Não iniciada | Ações sensíveis identificam extensão e comando |
| Testar permissões e tentativas inválidas | Não iniciada | Acesso não autorizado é bloqueado e auditável |

## 8. Revisão, qualidade e homologação

| Etapa | Status | Critério |
|---|---|---|
| Executar lint, typecheck e testes | Não iniciada | Todos passam |
| Executar build da aplicação | Não iniciada | Build passa no ambiente suportado |
| Validar projetos legados | Não iniciada | Sem regressões |
| Validar criação/edição 2D e 3D | Não iniciada | Dimensão preservada |
| Validar Game Editor com contexto completo | Não iniciada | Todos os subsistemas necessários recebem os dados |
| Validar exportação/importação completa | Não iniciada | Round-trip sem perda |
| Atualizar documentação e evidências | Não iniciada | TODO, arquitetura e notas de release atualizados |
| Abrir PR para homologa | Não iniciada | PR com resumo, testes, riscos e screenshots quando aplicável |
| Revisar CI e feedback do PR | Não iniciada | Pendências corrigidas |
| Homologar e concluir | Não iniciada | Aprovação explícita; merge somente após revisão |

## 9. Estratégia de branches e PRs

Cada conjunto de implementação deve ocorrer em branch própria, criada a partir de `homologa` atualizada. A sequência sugerida:

1. `feature/project-manifest` — contrato, schema, validação e migrações.
2. `feature/project-core` — serviço central, persistência e eventos.
3. `feature/project-creation` — criação, categorias, níveis e templates.
4. `feature/project-settings-editor` — editor de configurações e dimensão somente leitura.
5. `feature/game-editor-project-context` — integração do Game Editor.
6. `feature/light-project-package` — exportação/importação completa.
7. `feature/project-extension-access` — API e permissões para extensões.

As branches são propostas e podem ser agrupadas quando houver dependência técnica clara, mas cada conjunto de alterações deve permanecer isolado e rastreável. Abrir PRs para `homologa`; não fazer commits diretamente em `homologa` nem em `main`.

## 10. Registro de execução

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-11-27 | `docs/project-configuration-architecture` / PR #5 | Documentação arquitetural e TODO integrados em `homologa` | PR #5 merged | Concluída |

Atualizar este registro em cada etapa. Quando a documentação desta branch for revisada e o PR aberto, alterar o status correspondente para **Revisão**.


### Implementação inicial — `feature/project-manifest-core`

**Status:** Em desenvolvimento

- [x] Criar contrato TypeScript inicial `ProjectManifest` com versão de esquema.
- [x] Criar normalização de projetos legados para manifesto v1 em memória.
- [x] Persistir o manifesto junto ao registro local do projeto.
- [x] Criar fachada Project Core para consulta, salvamento, atualizações e eventos.
- [x] Impedir alteração de dimensão no salvamento, inclusive quando existe manifesto fornecido.
- [x] Desabilitar seleção de dimensão no formulário de edição.
- [x] Carregar o contexto do Game Editor por meio do Project Core.
- [ ] Fazer build/typecheck e corrigir eventuais erros.
- [ ] Adicionar testes automatizados de validação, migração e imutabilidade.
- [ ] Integrar Settings Editor e Game Editor com atualização observável do contexto.
- [ ] Migrar persistência oficial de localStorage para o diretório do projeto via bridge C#/MAUI.

**Limitações desta entrega:** o schema v1 cobre os campos que já existem no frontend e reserva objetos extensíveis para categorias ainda não suportadas pela engine. A persistência continua em localStorage nesta etapa; ainda não foi gravado `project.manifest` na pasta física. A serialização .light completa também não faz parte desta branch.

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-11-27 | `feature/project-manifest-core` / [PR #6](https://github.com/User82bit/Lumenion/pull/6) | Manifesto v1 inicial, Project Core, bloqueio de dimensão e contexto do Game Editor | PR integrado em `homologa` em 2026-12-01; build/typecheck e testes automatizados continuam pendentes | Concluída |


### Implementação de persistência física — `feature/project-manifest-disk-persistence`

**Status:** Em desenvolvimento  
**Branch:** `feature/project-manifest-disk-persistence`  
**PR:** [#7 — feat: persist project manifest on disk](https://github.com/User82bit/Lumenion/pull/7), integrado em `homologa` em 2026-12-01.

#### Auditoria da bridge C#/MAUI

- [x] Confirmado que a bridge já cria diretórios de projeto em `Documents/Lumenion Projects/CSharp|LumenScript/<nome>` no Windows.
- [x] Confirmado que a bridge anterior só oferecia operações de seleção/exportação de `.light`, criação de pasta e leitura de árvore; não havia leitura/gravação de `project.manifest`.
- [x] Confirmado que a criação de pasta e salvamento nativo existentes não têm suporte equivalente implementado para todas as plataformas.
- [x] Registrado que o frontend ainda usa `localStorage` para listar e carregar projetos; a gravação do manifesto físico é uma primeira etapa de persistência, não a migração completa da fonte de verdade.

#### Alterações desta etapa

- [x] Adicionar `SalvarManifestoProjeto` e `LerManifestoProjeto` à bridge C#.
- [x] Limitar as operações à raiz `Documents/Lumenion Projects`, impedindo caminhos fora da pasta de projetos.
- [x] Validar JSON e versão `manifestVersion: 1` no lado nativo.
- [x] Limitar o manifesto a 2 MB.
- [x] Gravar primeiro em arquivo temporário e substituir `project.manifest` somente após a escrita terminar.
- [x] Expor as operações no hook `useBridge`.
- [x] Criar `project-disk-store.ts` para validar antes de gravar e validar novamente ao ler.
- [x] Gravar o manifesto ao criar, editar ou importar um projeto quando a pasta física estiver disponível.
- [ ] Carregar o manifesto físico na inicialização e reconciliar o índice local sem perda de dados.
- [ ] Migrar projetos legados automaticamente e tratar conflitos de identidade/caminho.
- [ ] Implementar operações equivalentes para Android, iOS e Mac Catalyst.
- [ ] Adicionar testes automatizados e executar build C#/MAUI + TypeScript.

#### Limitações e riscos conhecidos

- O suporte nativo desta entrega é somente Windows, alinhado ao suporte já existente de criação de diretórios. Outras plataformas retornam erro explícito em vez de simular persistência.
- O `localStorage` ainda alimenta a lista e a abertura dos projetos. O manifesto físico é gravado como cópia durável, mas ainda não é a autoridade de leitura na inicialização.
- Projetos antigos sem `folderPath` recebem uma pasta ao serem editados; a migração não é automática para todos os projetos.
- A importação atual de `.light` ainda não extrai todos os arquivos reais do pacote. Esta etapa cria a pasta e grava o manifesto resultante, sem afirmar que cenas, scripts e assets foram restaurados fisicamente.
- Imagens selecionadas ainda podem usar URLs `blob:`; a cópia dos arquivos para Assets e a troca por referências estáveis ficam para a etapa de assets.
- Build e testes não foram executados neste ambiente; a etapa permanece em desenvolvimento até validação do CI e testes locais.

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `feature/project-manifest-disk-persistence` / [PR #7](https://github.com/User82bit/Lumenion/pull/7) | Auditoria da bridge e primeira gravação/leitura física de `project.manifest` no Windows; integração com criação, edição e importação | PR integrado em `homologa`; build e testes ainda pendentes | Concluída |


### Revisão do menu de criação — `feature/project-creation-menu`

**Status:** Em desenvolvimento  
**Branch:** `feature/project-creation-menu`  
**PR:** [#8 — feat: improve project creation menu and templates](https://github.com/User82bit/Lumenion/pull/8), integrado em `homologa` em 2026-12-01.

#### Correções do fluxo existente

- [x] Corrigir a detecção do modo de edição para comparar explicitamente com `null`, evitando tratar ID `0` como criação.
- [x] Corrigir o padrão de VSync na importação de projetos antigos: ausência do campo preserva o default, em vez de desligar a opção.
- [x] Validar largura/altura como inteiros e dentro dos limites de 320×200 a 7680×4320.
- [x] Validar gravidade entre 0 e 100 e normalizar valores antigos inválidos.
- [x] Corrigir a seleção de dimensão para que os atalhos 2D/3D realmente troquem a dimensão somente durante a criação.
- [x] Preservar o identificador do template no `ProjectConfig`, no manifesto e na exportação/importação textual atual.

#### Novas opções e organização

- [x] Criar presets: Plataforma 2D, Visão superior 2D, Estratégia 2D, Primeira pessoa 3D, Terceira pessoa 3D, Estratégia 3D e Personalizado.
- [x] Aplicar dimensão, resolução, VSync e gravidade coerentes ao selecionar um template.
- [x] Adicionar presets de resolução HD, HD+, Full HD, QHD e 4K, além de resolução personalizada.
- [x] Separar opções em Projeto, Programação, Display, Física e Diagnóstico.
- [x] Adicionar modos Simples e Avançado; Física e Diagnóstico aparecem no modo avançado.
- [x] Reorganizar o formulário para telas menores.
- [ ] Revisar acessibilidade, foco e mensagens de validação visual.
- [ ] Executar TypeScript build, lint e validação manual no desktop/mobile.
- [ ] Confirmar que todos os templates abrem no Game Editor sem presumir recursos de engine ainda não implementados.

#### Limites explícitos

Os templates configuram somente os campos que a engine já expõe no modelo atual: dimensão, resolução, VSync e gravidade. Os nomes dos templates descrevem presets de partida; eles não criam automaticamente controlador de personagem, câmera, cenas, sistemas de combate ou mecânicas de jogo. Essas capacidades dependem de implementação futura no Game Editor/engine.

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `feature/project-creation-menu` / [PR #8](https://github.com/User82bit/Lumenion/pull/8) | Reformulação do menu, validação de campos, presets 2D/3D e modos Simples/Avançado | PR integrado em `homologa`; build/lint e teste manual continuam pendentes | Concluída |


### Reconciliação do manifesto físico — `feature/project-manifest-reconciliation`

**Status:** Em desenvolvimento  
**Branch:** `feature/project-manifest-reconciliation`  
**PR:** [#9 — feat: reconcile project manifest with local index](https://github.com/User82bit/Lumenion/pull/9), integrado em `homologa` em 2026-12-01.

#### Implementação realizada nesta branch

- [x] Adicionar atualização do índice local a partir de um manifesto físico validado.
- [x] Validar a identidade do manifesto contra o ID do registro local.
- [x] Preservar a imutabilidade da dimensão durante a restauração.
- [x] Comparar `identity.updatedAt` do manifesto físico e do índice local para resolver divergências.
- [x] Migrar para disco os manifestos ausentes quando o projeto já possui pasta física.
- [x] Executar reconciliação ao carregar a Home, exibindo primeiro o índice local e atualizando a lista após a leitura.
- [x] Registrar falhas por projeto sem apagar dados locais.
- [ ] Testar cenários de manifesto ausente, inválido, divergente e mais recente.
- [ ] Adicionar testes automatizados para reconciliação e reconstrução do registro.
- [ ] Executar typecheck, lint, testes e build C#/MAUI.
- [ ] Implementar enumeração segura de diretórios para reconstruir o índice quando não houver registro local.
- [ ] Definir migração assistida para projetos sem `folderPath`, incluindo colisões de nomes.
- [ ] Implementar bridge equivalente para Android, iOS e Mac Catalyst.

#### Política de conflito inicial

O timestamp `identity.updatedAt` decide qual cópia prevalece. O manifesto físico vence quando seu timestamp é maior ou igual ao do índice; caso contrário, a versão local é gravada no disco. A estratégia evita sobrescrever uma cópia mais recente com uma mais antiga, mas ainda não substitui controle de concorrência/versionamento por revisão.

#### Limitações conhecidas

A reconstrução só percorre projetos já listados no `localStorage`; não há enumeração da raiz física nesta etapa. Projetos sem pasta são preservados e ignorados. A sincronização cobre apenas os campos presentes no manifesto v1, não os arquivos reais de cenas, scripts ou assets.

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `feature/project-manifest-reconciliation` / [PR #9](https://github.com/User82bit/Lumenion/pull/9) | Serviço de reconciliação, atualização do índice a partir do manifesto validado e execução na inicialização da Home | PR integrado em `homologa`; validação real do CI identificou falhas C# preexistentes que estão sendo corrigidas na etapa seguinte | Concluída |


### Descoberta de diretórios e reconstrução do índice — `feature/project-manifest-directory-discovery`

**Status:** Revisão  
**Branch:** `feature/project-manifest-directory-discovery`  
**PR:** [#13 — feat: rebuild project index from physical manifests](https://github.com/User82bit/Lumenion/pull/13), aberto para `homologa`.

#### Análise do CI anterior — PR #12

Execução analisada: [GitHub Actions run #46632871936](https://github.com/User82bit/Lumenion/actions/runs/46632871936), commit `56dad8c1a7e0239dcf243e853c50d1ed2eebc06b`.

- [x] Frontend React/TypeScript: npm ci, Oxlint e build TypeScript/Vite aprovados.
- [x] Backend: instalação do workload MAUI Android e restore aprovados.
- [x] Identificar falhas reais de compilação C#.
- [x] Corrigir acessibilidade inconsistente do retorno de `ExtensionsService.WriteCMD`, substituindo o tipo interno `resolve` por `CommandResult` público com propriedades serializáveis.
- [x] Remover injeção não utilizada de `EngineService` do componente `JsBridge.razor`; a classe de serviço já existe no namespace C# e continua registrada no DI.
- [ ] Reexecutar CI no PR desta etapa e confirmar build Android aprovado.

Erros identificados no log original:
- `CS0050`: `WriteCMD(string)` era público e retornava `resolve`, tipo interno.
- `CS0246`: `JsBridge.razor` referenciava `EngineService` sem import de namespace; a injeção não era utilizada.

#### Descoberta e restauração física

- [x] Criar DTO nativo com nome, caminho e modo de programação.
- [x] Adicionar `ListarProjetosNoDisco` à bridge C#.
- [x] Enumerar somente filhos diretos de `Documents/Lumenion Projects/CSharp` e `LumenScript`.
- [x] Ignorar diretórios sem manifesto, links/reparse points e entradas inacessíveis.
- [x] Restringir operações de leitura/gravação a diretórios diretos das categorias autorizadas.
- [x] Expor a enumeração no hook `useBridge`.
- [x] Restaurar registros ausentes do índice a partir de manifestos v1 válidos.
- [x] Validar IDs, duplicidade, caminho já associado, dimensão e correspondência entre categoria e modo de programação.
- [x] Preservar a cópia local quando seu timestamp for mais recente e gravá-la no diretório descoberto.
- [x] Integrar a reconstrução ao carregamento da Home.
- [ ] Testar perda total do `localStorage`, duplicidade de IDs, manifesto inválido e diretório inacessível.
- [ ] Executar lint, typecheck, build frontend e build Android pelo CI.
- [ ] Implementar enumeração equivalente para Android, iOS e Mac Catalyst.
- [ ] Definir recuperação/migração assistida de pastas antigas sem manifesto.

#### Limitações

A enumeração e a persistência física continuam Windows-only. Projetos sem manifesto não podem ser reconstruídos após perda do índice, e a recuperação não materializa cenas, scripts ou assets. O manifesto é a fonte da identidade; o nome da pasta não é usado para inventar um ID.

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `feature/project-manifest-directory-discovery` / [PR #13](https://github.com/User82bit/Lumenion/pull/13) | Enumeração segura, reconstrução do índice, correções dos dois erros C# revelados pelo CI e documentação | Frontend aprovado; jobs de backend ainda em execução; testes de cenários reais pendentes | Revisão |
