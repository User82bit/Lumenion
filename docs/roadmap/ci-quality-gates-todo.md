# TODO — CI de backend e frontend

**Branch:** `ci/backend-frontend-quality-gates`  
**PR:** [#10 — ci: add independent backend and frontend quality gates](https://github.com/User82bit/Lumenion/pull/10)  
**PR de destino:** `homologa`  
**Estado geral:** Revisão  
**Escopo:** CI do backend C#/.NET MAUI e frontend React + TypeScript/TSX.

## Legenda

- **Não iniciada:** trabalho ainda não começou.
- **Em desenvolvimento:** implementação em andamento.
- **Concluída:** configuração implementada e validada por execução real.
- **Revisão:** aguardando revisão técnica/homologação ou correções.

## 1. Backend C# / .NET MAUI

| Etapa | Status | Critério |
|---|---|---|
| Auditar estrutura .NET e Target Frameworks | Concluída | Confirmado .NET 10 MAUI com alvo Android disponível em Linux |
| Criar workflow de backend | Concluída | Workflow separado em `.github/workflows/backend-dotnet.yml` |
| Configurar Java e Android SDK | Concluída | Ambiente de build Android configurado no runner |
| Instalar workload MAUI Android | Concluída | Workload instalado antes do restore |
| Restaurar dependências | Concluída | Etapa de restore configurada para o alvo Android |
| Compilar em Release | Concluída | Etapa de build configurada com `--no-restore` |
| Executar workflow no GitHub Actions | Revisão | PR #12: frontend aprovado; backend falhou em dois erros de compilação C# (CS0050 e CS0246) |

## 2. Frontend TypeScript / TSX

| Etapa | Status | Critério |
|---|---|---|
| Auditar scripts e lockfile | Concluída | Confirmados `npm ci`, `lint` e `build` |
| Criar workflow de frontend | Concluída | Workflow separado em `.github/workflows/frontend-typescript.yml` |
| Configurar Node.js e cache npm | Concluída | Node 22 e cache baseado no package-lock |
| Instalar dependências | Concluída | Etapa `npm ci` configurada |
| Executar lint | Concluída | Etapa `npm run lint` configurada |
| Verificar projetos TypeScript | Concluída | Etapa `npx tsc -b --pretty false` configurada |
| Gerar build de produção | Concluída | Etapa `npm run build` configurada |
| Executar workflow no GitHub Actions | Concluída | PR #12: lint, TypeScript e build Vite passaram |

## 3. Integração e homologação

| Etapa | Status | Critério |
|---|---|---|
| Restringir execução por caminhos | Concluída | Backend e frontend executam independentemente conforme arquivos alterados |
| Configurar PRs para main e homologa | Concluída | Ambos os workflows observam PRs para as branches de integração |
| Documentar comandos e escopo | Concluída | Este TODO e documentação de CI atualizados |
| Verificar execução dos workflows no GitHub | Não iniciada | Ambos os checks verdes em execução real |
| Revisar eventuais falhas preexistentes | Não iniciada | Falhas corrigidas ou registradas sem mascarar erros |
| Abrir PR para homologa | Concluída | PR #10 aberto |
| Revisar e homologar | Revisão | Revisão técnica e aprovação antes do merge |

## 4. Decisões técnicas

- Os workflows são independentes: alterações apenas em `frontend/**` não disparam o build .NET e alterações apenas em arquivos C#/.NET não disparam o pipeline frontend.
- Ambos são executados em `push` para `main` e `homologa`, em Pull Requests direcionados a essas branches e manualmente via `workflow_dispatch`.
- O backend usa Linux para compilar o alvo `net10.0-android`, instalando Java 17, Android SDK e workload `maui-android`. Os alvos iOS, Mac Catalyst e Windows não são compilados neste runner Linux.
- O frontend usa Node.js 22, instalação reproduzível via lockfile, Oxlint, TypeScript build mode e Vite.
- O workflow não usa `continue-on-error`: falhas de lint, tipos ou compilação reprovam o job.
- A primeira execução do backend falhou antes da compilação: `android-actions/setup-android@v3` tentou instalar o pacote legado `tools`, que não existe mais no repositório do SDK. A etapa foi removida e substituída pelo alvo oficial `InstallAndroidDependencies` do MAUI, que provisiona os componentes Android necessários.
- O frontend passou em uma execução real (lint, TypeScript e Vite) no commit anterior. Uma nova execução está sendo feita para o HEAD mais recente.
- A configuração do backend corrigida ainda precisa concluir restore e build; não marcar os checks como aprovados antes disso.

## 5. Registro de execução

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `ci/backend-frontend-quality-gates` / [PR #10](https://github.com/User82bit/Lumenion/pull/10) | Workflows independentes; backend ajustado após falha do pacote Android legado; documentação e índice atualizados | Frontend passou no commit anterior; nova execução em andamento. Backend anterior falhou na preparação do SDK; workflow corrigido em validação | Revisão |


## 6. Análise da execução consolidada — PR #12

- Execução analisada: [run #46632871936](https://github.com/User82bit/Lumenion/actions/runs/46632871936).
- Frontend: aprovado em todas as etapas, incluindo instalação, lint e build.
- Backend: workload MAUI Android e restore aprovados; build falhou com:
  - `CS0050` — `ExtensionsService.WriteCMD` retornava tipo menos acessível que o método.
  - `CS0246` — `JsBridge.razor` não resolvia o tipo `EngineService` por uma injeção não utilizada sem namespace importado.
- Correções aplicadas na branch `feature/project-manifest-directory-discovery`; aguardar nova execução para comprovar a correção.
- Não marcar o gate de backend como concluído até o job Android passar.
