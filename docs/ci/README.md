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
