# Migração nativa — TODO
Branch: migration/rust-cpp-foundation → homologa

## Estados
Não iniciado | Em desenvolvimento | Concluído | Revisão

| Etapa | Estado | Evidência / saída |
|---|---|---|
| Levantamento inicial | Concluído | Lumenion.csproj, MauiProgram.cs, MainPage.xaml, ExtensionsService.cs, frontend/package.json e CI inspecionados; inventário integral ainda pendente. |
| Base Cargo e ABI C | Revisão | Código e testes adicionados; CI Windows pendente. |
| Inventário integral dos serviços e bridge Blazor | Não iniciado | Clonar repositório e mapear contratos e formatos persistidos. |
| Host Rust + WebView2 | Não iniciado | Preservar React, navegação, diálogos e comandos; considerar Tauri 2 após avaliação. |
| Migrar serviços de projetos | Não iniciado | Testes de paridade, leitura de projetos antigos e exportação sem perda. |
| Sandbox de extensões Rust | Não iniciado | Portar e repetir PoC AppContainer/Job Object, ACL, IPC e testes negativos; falhar fechado. |
| SDK C++ para jogos | Em desenvolvimento | Header de versão e teste de link inicial; ciclo de vida, entidades, build e carregamento ainda pendentes. |
| Runtime gráfico e de jogos | Não iniciado | Definir renderer, ECS, assets, física e loop com benchmarks. |
| Remover MAUI/.NET | Não iniciado | Somente após paridade funcional, segurança, empacotamento e CI Windows. |

## Decisão proposta
Rust passa a ser o destino do host e do núcleo; C++20 será a linguagem inicial de scripts nativos de jogos compilados, não das extensões do editor. TypeScript/Node/V8 e Named Pipes/JSON-RPC permanecem como contratos de extensões. O histórico C# + Rust em docs/extensions permanece válido para a implementação legada até a migração do host. Não há mudança nas permissões existentes neste PR.

A ABI entre Rust e C++ usa extern C, tipos de tamanho fixo e versionamento. Não transportar objetos STL/Rust, exceções ou panics pela fronteira. Futuramente usar handles opacos e ownership explícito. DLLs de jogos são código nativo com privilégios do processo: não tratá-las como sandbox; conteúdo não confiável exige isolamento próprio e consentimento. Nenhum carregador de DLL foi implementado.

## Validação
Este PR é uma fundação incremental, não uma substituição funcional do editor. C# permanece como host de produção. Não foi possível clonar por falta de DNS neste ambiente; arquivos acessados via GitHub e nenhum teste Windows executado localmente. CI novo deverá validar Cargo, Clippy, formatação e link C++/Rust. Preservar CI existente e não fazer merge antes da revisão.

Referências técnicas: https://doc.rust-lang.org/nomicon/ffi.html ; https://learn.microsoft.com/en-us/microsoft-edge/webview2/ ; https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects .
