# Migração nativa — TODO
Branch: migration/settings-workspace → homologa

## Estados
Não iniciado | Em desenvolvimento | Concluído | Revisão

| Etapa | Estado | Evidência / saída |
|---|---|---|
| Levantamento inicial | Concluído | Lumenion.csproj, MauiProgram.cs, MainPage.xaml, ExtensionsService.cs, frontend/package.json e CI inspecionados; inventário integral ainda pendente. |
| Base Cargo e ABI C | Revisão | Código e testes adicionados; CI Windows pendente. |
| Inventário integral dos serviços e bridge Blazor | Não iniciado | Clonar repositório e mapear contratos e formatos persistidos. |
| Host Tauri 2 + Dioxus Web (WASM) | Em desenvolvimento | Scaffold em editor/ entregue; CI e paridade pendentes. Migrar React/TSX para Dioxus Web, preservando navegação, diálogos, comandos, design e contratos; Tauri 2 será o host Windows. |
| Migrar serviços de projetos | Em desenvolvimento | Testes de paridade, leitura de projetos antigos e exportação sem perda. |
| Sandbox de extensões Rust | Não iniciado | Portar e repetir PoC AppContainer/Job Object, ACL, IPC e testes negativos; falhar fechado. |
| SDK C++ para jogos | Em desenvolvimento | Header de versão e teste de link inicial; ciclo de vida, entidades, build e carregamento ainda pendentes. |
| Runtime gráfico e de jogos | Não iniciado | Definir renderer, ECS, assets, física e loop com benchmarks. |
| Remover MAUI/.NET | Não iniciado | Somente após paridade funcional, segurança, empacotamento e CI Windows. |

## Decisão proposta
Rust passa a ser o destino do host, do núcleo e da interface principal. Decisão do usuário de 2026-12-22: Tauri 2 + Dioxus, seguindo UmbrellA-Application. Usar Dioxus Web no WebView do Tauri, sem segundo host Dioxus Desktop; Configuração e versões confirmadas em Aplication-Core-UI da UmbrellA-Application (Dioxus 0.7, Tauri 2, edition 2024, dist/public). Migrar componentes React/TSX e bridge Blazor gradualmente; preservar CSS, funcionalidades, formatos de projeto e API de extensões TypeScript. Remover React e MAUI somente após paridade e CI. C++ permanece para jogos; C++20 será a linguagem inicial de scripts nativos de jogos compilados, não das extensões do editor. TypeScript/Node/V8 e Named Pipes/JSON-RPC permanecem como contratos de extensões. O histórico C# + Rust em docs/extensions permanece válido para a implementação legada até a migração do host. Não há mudança nas permissões existentes neste PR.

A ABI entre Rust e C++ usa extern C, tipos de tamanho fixo e versionamento. Não transportar objetos STL/Rust, exceções ou panics pela fronteira. Futuramente usar handles opacos e ownership explícito. DLLs de jogos são código nativo com privilégios do processo: não tratá-las como sandbox; conteúdo não confiável exige isolamento próprio e consentimento. Nenhum carregador de DLL foi implementado.

## Validação
Este PR é uma fundação incremental, não uma substituição funcional do editor. C# permanece como host de produção. Não foi possível clonar por falta de DNS neste ambiente; arquivos acessados via GitHub e nenhum teste Windows executado localmente. CI novo deverá validar Cargo, Clippy, formatação e link C++/Rust. Preservar CI existente e não fazer merge antes da revisão.

Referências técnicas: https://doc.rust-lang.org/nomicon/ffi.html ; https://learn.microsoft.com/en-us/microsoft-edge/webview2/ ; https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects .

## Interface — critérios de migração
- Não iniciado: inventariar telas, componentes, estado, estilos e chamadas nativas; consultar UmbrellA-Application.
- Revisão: scaffold Tauri 2 + Dioxus Web 0.7 e pipeline WASM adicionados; CI Windows ainda não validado.
- Não iniciado: portar home, criação de projetos, editor de configurações, editor de jogos e marketplace.
- Não iniciado: validar build Windows, IPC, persistência, navegação e paridade visual.
- Revisão: remover frontend React somente após aprovação dos testes.

## Etapa 2 — editor nativo
- Concluído: arquivos do scaffold, documentação de execução e comando Rust de consulta da ABI.
- Revisão: build WASM, build Windows e CSP; workflow editor-migration.yml adicionado, execução não confirmada.
- Em desenvolvimento: integração UI/IPC (comando registrado, ainda não consumido).
- Não iniciado: Cargo.lock, ícone e instalador, migração de telas e serviços.
- Sem testes locais; interface de prévia não substitui editor legado. CSP restritiva inicial e bundle desativado são decisões provisórias.

## Etapa 3 — Home e navegação
- Concluído: inventário de App.tsx, HomePage, LeftBar, MainContent e estilos de layout e tema.
- Revisão: shell Dioxus, abas Arquivos/Extensões/Configurações, alternância de painéis, tema claro/escuro e teste unitário de navegação.
- Em desenvolvimento: paridade da Home; ações dependentes de serviços explicitamente desativadas.
- Não iniciado: índice de projetos, reconciliação de manifestos, criação, edição, importação/exportação .light, rota /editor/:id, redimensionamento de painéis e marketplace.
- Sem teste local; CI deve executar teste de navegação e build. Não há dados fictícios nem escrita em projetos. CSS adaptado, paridade visual ainda não validada.

## Etapa 4 — descoberta física (somente leitura)
- Concluído: inspeção dos contratos project-manifest, project-store, project-disk-store, reconciliation e useBridge.
- Revisão: descoberta Documents/Lumenion Projects/CSharp|LumenScript, resumo v1, rejeição de IDs duplicados, limite 8 MiB, exclusão de links/reparse points, IPC sem caminhos fornecidos pelo cliente, Home com estados de erro e atualização.
- Em desenvolvimento: validação integral do manifesto e testes de integração; o parser atual valida apenas campos do resumo, não autoriza abrir/editar.
- Não iniciado: reconciliação do cache MAUI, escrita física, criação, C++ como modo de projeto, importação/exportação .light e editores.
- Nenhuma escrita em projetos; não há migração automática de C# para C++. Proteções de links não são garantia contra corrida de filesystem. Global Tauri habilitado para IPC, sem plugins de shell/filesystem. Testes locais e formatação não confirmados.

## Etapa 5 — Project Core (modelo)
- Concluído: modelo tipado do manifesto v1, campos adicionais preservados via flatten, enum C++ (cpp), descoberta da categoria Cpp.
- Revisão: validação estrutural, limites de resolução/gravidade, templates, identidade e invariantes de atualização; testes adicionados, execução pendente.
- Em desenvolvimento: persistência e criação; validate_update ainda não ligado a uma operação de escrita.
- Não iniciado: reconciliação cache MAUI, criação física, IPC de edição, exportação .light e compilação de scripts C++.
- Decisões provisórias: modo de scripting imutável em atualizações comuns; categoria Cpp; validação mais estrita pode excluir manifestos legados antes aceitos. Não altera arquivos existentes. Caminhos de conteúdo são dados, não autorizados para acesso. CI e formatação não verificados.

## Etapa 6 — criação física
- Revisão: formulário Dioxus, IPC create_project, manifesto v1, diretórios Cpp/<id>/Scenes|Scripts|Assets, publicação por hard link sem sobrescrita, atualização da Home.
- Em desenvolvimento: persistência de atualizações e reconciliação do cache legado.
- Não iniciado: edição, templates com conteúdo, imagem, importação/exportação, build C++.
- Decisões: ID temporal e pasta numérica, somente C++ e template custom na criação inicial; hard link requer filesystem compatível (NTFS esperado). Falhas deixam pasta incompleta para recuperação manual. Não há garantia contra corrida de filesystem ou colisão com IDs legados. CI, formatação e testes de integração não executados localmente.

## Etapa 7 — configurações iniciais
- Revisão: leitura individual Cpp/<id>, edição Geral/Vídeo/Física/Depuração, estrutura somente leitura, IPC, validação e publicação por rename, conflito por updatedAt.
- Em desenvolvimento: painel inicial embutido no cartão; editor dedicado, testes de persistência e controle de conflitos entre processos.
- Não iniciado: edição legada, reconciliação, Renderização/Áudio/Entrada/Câmera/Avançado, editor de jogos e exportação.
- Decisões: somente projetos C++ em pastas numéricas; timestamp não detecta alterações externas sem atualização de timestamp; mutex apenas local; arquivo pendente mantido em falha; sem garantia contra corrida de filesystem. CI e formatação não verificados.

## Etapa 8 — workspace de configurações
- Revisão: tela dedicada em estado de navegação Dioxus, dez categorias, cinco funcionais, rascunho separado da última gravação, restauração, confirmação de descarte ao voltar, validação de entradas numéricas antes de IPC.
- Em desenvolvimento: validação de persistência e recuperação; proteção contra fechamento da janela ainda pendente.
- Não iniciado: opções funcionais Renderização/Áudio/Entrada/Câmera/Avançado, contrato de abertura do editor de jogos, reconciliação legada.
- Decisão: categorias sem runtime ficam explicitamente reservadas; restauração significa última gravação, não defaults. Sem testes locais ou CI confirmado; não há nova alteração no backend.
