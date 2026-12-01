# CI — Backend C# e Frontend TypeScript

## Objetivo

Executar verificações automatizadas no GitHub Actions para reduzir regressões no backend .NET MAUI (C#) e no frontend React + TypeScript (TS/TSX).

## Tecnologias adotadas

### Frontend

- GitHub Actions como orquestrador.
- Node.js 24.
- `npm ci` para instalação reproduzível pelo `package-lock.json`.
- Oxlint (`npm run lint`) para análise estática.
- TypeScript (`tsc -b`, executado pelo script `npm run build`) para verificação de tipos.
- Vite (`vite build`) para validar a compilação de produção.

### Backend

- GitHub Actions em Ubuntu.
- .NET SDK 10.
- Workload `maui-android`.
- `dotnet restore` para restaurar dependências.
- `dotnet build -c Release -f net10.0-android` para compilar o alvo Android em Release.

O repositório contém um aplicativo .NET MAUI, não um serviço HTTP backend separado. Por isso, a pipeline C# valida a compilação do projeto MAUI para Android. Alvos Apple e Windows exigem runners apropriados e não são incluídos nesta primeira etapa.

## Gatilhos e regras

- Push em `main` e `homologa`.
- Pull requests direcionados a `main` e `homologa`.
- Execução manual via `workflow_dispatch`.
- Permissão mínima `contents: read`.
- Cancelamento de execuções antigas da mesma referência para economizar minutos.

## Processo de implementação

| Etapa | Status | Registro |
|---|---|---|
| Levantamento da estrutura C# e TSX/TS | Concluído | Identificados .NET MAUI 10 e React + TypeScript + Vite |
| Definição das verificações | Concluído | Lint, type-check, build frontend e build Android |
| Criação da branch isolada | Concluído | `ci/dotnet-frontend-pipelines`, baseada em `main` |
| Implementação do workflow | Concluído | `.github/workflows/ci.yml` |
| Documentação | Concluído | Este documento |
| Execução e validação no GitHub Actions | Em revisão | Aguardando execução após publicação da branch |
| Revisão e homologação | Não iniciada | PR direcionado à branch `homologa` |

## Como executar localmente

Frontend:

```bash
cd frontend
npm ci
npm run lint
npm run build
```

Backend (com .NET 10 e workload MAUI Android instalados):

```bash
dotnet workload install maui-android
dotnet restore Lumenion.csproj -p:TargetFramework=net10.0-android
dotnet build Lumenion.csproj --configuration Release --no-restore -f net10.0-android
```

## Critérios de aceite

- Os dois jobs devem concluir com sucesso.
- O job frontend deve passar pelo lint e pela compilação TypeScript/Vite.
- O job backend deve restaurar dependências e compilar o alvo Android em Release.
- O PR só deve ser considerado pronto para homologação após análise dos resultados reais do Actions.

## Limitações conhecidas e próximos passos

- Esta etapa não adiciona testes unitários/integrados porque ainda não foi identificada uma suíte de testes no repositório.
- A compilação Android não substitui builds específicos de iOS, Mac Catalyst ou Windows.
- Após a primeira execução, ajustar versões de actions/dependências caso o ambiente revele incompatibilidades.


## Primeira execução real — PR #12

Execução: [run #46632871936](https://github.com/User82bit/Lumenion/actions/runs/46632871936), commit `56dad8c1a7e0239dcf243e853c50d1ed2eebc06b`.

| Job | Resultado | Evidência |
|---|---|---|
| Frontend - TypeScript / React | Aprovado | `npm ci`, `npm run lint` e `npm run build` concluíram com sucesso |
| Backend - .NET MAUI (C#) | Falhou | Workload e restore passaram; build Android encontrou dois erros C# |

Erros C# reportados:

- `CS0050` em `Services/ExtensionsService.cs`: método público retornava o tipo interno `resolve`. Correção aplicada na branch `feature/project-manifest-directory-discovery`: tipo público `CommandResult` com propriedades públicas.
- `CS0246` em `Components/Pages/JsBridge.razor`: referência a `EngineService` não resolvida no Razor. A injeção não era utilizada e foi removida. A classe `EngineService` continua registrada no DI do MAUI e é usada como contêiner dos métodos JSInvokable.

A falha não foi causada pela instalação do workload nem pelo restore. A compilação encontrou defeitos preexistentes no código do aplicativo. As correções precisam ser confirmadas por uma nova execução; até lá, o gate C# permanece **Em revisão**.

## Histórico da pipeline

- PR #10 introduziu workflows independentes de backend e frontend.
- PR #12 adicionou o workflow consolidado `.github/workflows/ci.yml`.
- A execução real associada ao PR #12 confirmou o frontend verde e revelou os erros C# acima.
- A branch de descoberta física também corrige esses erros; o resultado final depende da nova execução do Actions.


## Execução da PR #13 — correção e validação contínua

- PR: [#13 — feat: rebuild project index from physical manifests](https://github.com/User82bit/Lumenion/pull/13).
- Frontend independente: [run #46634806379](https://github.com/User82bit/Lumenion/actions/runs/46634806379) — aprovado (lint, TypeScript project check e build de produção).
- Workflow consolidado: [run #46634806292](https://github.com/User82bit/Lumenion/actions/runs/46634806292) — frontend aprovado; backend Android ainda estava em execução na última consulta.
- Workflow backend independente: [run #46634806508](https://github.com/User82bit/Lumenion/actions/runs/46634806508) — workload MAUI instalado; preparação Android em andamento na última consulta.

O resultado de backend ainda não pode ser marcado como aprovado. Atualizar este documento após a conclusão dos jobs.
