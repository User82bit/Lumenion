# TODO — Design System e temas por extensão

**Status geral:** Não iniciada  
**Status da documentação:** Revisão  
**Direcionamento visual:** Aguardando análise e validação do usuário  
**Implementação:** Não autorizada/iniciada  
**Branch desta documentação:** `docs/design-system-extension-theming`  
**PR de destino:** `homologa`

## Legenda de status

- **Não iniciada:** etapa ainda não começou.
- **Em desenvolvimento:** trabalho ativo.
- **Concluída:** etapa implementada e validada com evidências.
- **Revisão:** aguardando revisão técnica, validação do usuário ou homologação.

> Este TODO documenta o planejamento. Criar esta documentação não significa iniciar a implementação visual ou aprovar as propostas arquiteturais.

## 1. Pesquisa e validação visual

| Etapa | Status | Critério |
|---|---|---|
| Registrar referências Fluent 2 e Windows 11 | Concluída | Fontes oficiais e princípios registrados |
| Registrar referências Linear, Raycast, Arc, Notion, Copilot, Loop, Dev Home e ferramentas de desenvolvimento | Concluída | Padrões e limites documentados |
| Consolidar navegação, sidebar, dashboards e composição desktop-first | Concluída | Diretrizes registradas na arquitetura |
| Consolidar cores, tipografia, materiais, profundidade e movimento | Concluída | Diretrizes iniciais documentadas |
| Apresentar pesquisa ao usuário | Revisão | Usuário analisa referências e recomendações |
| Validar linguagem visual e direção de arte | Não iniciada | Aprovação explícita do usuário |
| Validar decisões de arquitetura de tema e extensão | Não iniciada | Propostas confirmadas ou revisadas |

## 2. Arquitetura de tokens e temas

| Etapa | Status | Critério |
|---|---|---|
| Auditar estrutura atual do frontend e componentes | Não iniciada | Inventário de estilos, bibliotecas e pontos de entrada |
| Definir nomenclatura e schema versionado de tokens | Não iniciada | Contrato aprovado antes do código |
| Definir tokens primitivos e semânticos | Não iniciada | Tokens documentados e sem valores duplicados |
| Definir tokens de tipografia, espaçamento, forma e elevação | Não iniciada | Escalas consistentes e justificadas |
| Definir tokens de material e fallback | Não iniciada | Mica/Acrylic não são dependência funcional |
| Definir tokens de movimento e redução de movimento | Não iniciada | Preferências e acessibilidade cobertas |
| Definir tema claro | Não iniciada | Todos os tokens obrigatórios resolvidos |
| Definir tema escuro | Não iniciada | Paridade semântica com tema claro |
| Definir modo automático/sistema | Não iniciada | Mudança de preferência do SO tratada |
| Definir persistência da preferência do usuário | Não iniciada | Preferência restaurada sem flash visual indevido |

## 3. Personalização visual por extensões

| Etapa | Status | Critério |
|---|---|---|
| Auditar arquitetura geral de extensões, runtime e IPC | Não iniciada | Integração não cria mecanismo paralelo |
| Definir schema versionado do manifesto de tema | Não iniciada | Contrato e compatibilidade documentados |
| Definir tipos de contribuição (tema completo/parcial/preset/assets) | Não iniciada | Escopo público explícito |
| Definir permissões específicas de aparência | Não iniciada | Permissões mínimas e independentes de capacidades funcionais |
| Definir API pública de registro e remoção de tema | Não iniciada | Contrato consistente com runtime/IPC existente |
| Definir allowlist de tokens personalizáveis | Não iniciada | Tokens críticos protegidos |
| Definir validação de tipos, unidades, faixas e tamanhos | Não iniciada | Conteúdo inválido é rejeitado |
| Definir precedência e resolução de conflitos | Não iniciada | Resultado determinístico |
| Definir preview e confirmação do usuário | Não iniciada | Tema não ativa sem escolha explícita |
| Definir fallback e recuperação | Não iniciada | Tema inválido não impede abertura do app |
| Definir remoção e limpeza de contribuições | Não iniciada | Nenhum estilo residual após desativação |
| Definir política para fontes e assets de terceiros | Não iniciada | Sem carregamento remoto implícito |
| Definir compatibilidade e migração de schema | Não iniciada | Temas antigos tratados sem perda silenciosa |

## 4. Implementação futura — somente após aprovação

| Etapa | Status | Critério |
|---|---|---|
| Criar branch exclusiva para tokens e temas | Não iniciada | Branch criada a partir de `homologa` atualizada |
| Implementar tokens globais | Não iniciada | Tokens consumidos sem valores literais dispersos |
| Implementar Theme Provider/Resolver | Não iniciada | Estado central e tipado |
| Implementar temas claro e escuro | Não iniciada | Alternância consistente |
| Implementar modo sistema e persistência | Não iniciada | Preferência persistida e sincronizada |
| Migrar componentes gradualmente para tokens | Não iniciada | Sem regressões de comportamento |
| Implementar registry de temas de extensões | Não iniciada | Registro isolado e validado |
| Implementar preview, ativação e rollback | Não iniciada | Usuário controla ativação |
| Implementar validação de acessibilidade | Não iniciada | Temas não enfraquecem requisitos mínimos |

## 5. Qualidade, revisão e homologação

| Etapa | Status | Critério |
|---|---|---|
| Testes unitários do schema e resolver | Não iniciada | Casos válidos, inválidos e limites cobertos |
| Testes de tema claro/escuro/sistema | Não iniciada | Tokens obrigatórios resolvidos |
| Testes de extensões malformadas/incompatíveis | Não iniciada | Falha isolada e diagnóstico claro |
| Testes de conflito e rollback | Não iniciada | Resultado determinístico e recuperação |
| Testes de contraste, foco e teclado | Não iniciada | Requisitos de acessibilidade atendidos |
| Validar Windows e demais plataformas suportadas | Não iniciada | Fallbacks documentados e testados |
| Executar lint, typecheck, testes e build | Não iniciada | CI aprovado |
| Atualizar arquitetura, TODO e changelog | Não iniciada | Evidências e limitações registradas |
| Abrir PR para `homologa` | Não iniciada | PR descreve escopo, testes, riscos e screenshots |
| Revisar CI e feedback | Não iniciada | Pendências corrigidas |
| Homologar | Não iniciada | Aprovação explícita antes do merge |

## 6. Regras de execução

1. Nenhuma implementação visual começa antes da validação explícita do usuário.
2. Cada etapa de implementação usa branch própria, criada a partir de `homologa` atualizada.
3. Não fazer commits diretamente em `main` ou `homologa`.
4. Abrir PR direcionado a `homologa`.
5. Atualizar este TODO e a documentação arquitetural durante cada etapa.
6. Não marcar como **Concluída** sem testes/evidências reais.
7. Registrar limitações, decisões pendentes, CI, commits e PRs.
8. Não permitir que extensões de tema executem código arbitrário ou contornem as permissões do host.

## 7. Registro de execução

| Data | Branch/PR | Alterações | Testes/evidências | Status |
|---|---|---|---|---|
| 2026-12-01 | `docs/design-system-extension-theming` / PR a abrir | Documentação de direção visual, arquitetura de tokens/temas e personalização por extensões | Revisão documental; nenhuma implementação ou teste de código realizado | Revisão |
