# Arquitetura proposta do Design System e da personalização visual por extensões

**Status do documento:** Proposta para análise  
**Status da implementação:** Não iniciada  
**Status da decisão visual:** Aguardando análise e validação do usuário  
**Branch de documentação:** `docs/design-system-extension-theming`  
**PR de destino:** `homologa`  
**Escopo:** fundamentos visuais, tokens globais, temas claro/escuro, materiais, componentes e integração segura com extensões.

> Este documento registra uma proposta arquitetural e requisitos para discussão. Não aprova uma identidade visual final, não define um contrato público definitivo e não autoriza implementação. A implementação depende da análise e validação explícita do direcionamento visual.

## 1. Objetivo

Estabelecer uma base para a futura linguagem visual do Lumenion, adequada a uma aplicação desktop de produtividade construída com React e TypeScript. A arquitetura deve permitir evolução consistente da interface, alternância entre temas claro e escuro e personalização por extensões sem permitir que uma extensão comprometa a estabilidade, a acessibilidade ou a segurança da aplicação.

O princípio central é separar:

1. **Design tokens:** valores semânticos e globais consumidos pela interface.
2. **Temas:** conjuntos de valores que resolvem os tokens para uma aparência coerente.
3. **Componentes:** elementos de interface que consomem tokens, sem depender diretamente de cores específicas.
4. **Extensões de aparência:** pacotes declarativos que solicitam personalizações dentro de uma superfície pública e validada.
5. **Runtime/Host:** autoridade que valida, aplica, remove e audita contribuições de extensões.

## 2. Direcionamento visual de referência

A pesquisa inicial aponta convergência entre os seguintes padrões:

| Referência | Padrões aproveitáveis | Limites para o Lumenion |
|---|---|---|
| Microsoft Fluent 2 | Tokens semânticos, consistência de componentes, hierarquia, acessibilidade e materiais | Adaptar ao desktop e à arquitetura real do Lumenion |
| Windows 11 | Superfícies em camadas, Mica/Acrylic, navegação clara e sensação de calma | Não simular transparência nativa quando a plataforma não oferecer suporte |
| Microsoft Copilot e Loop | Conteúdo organizado, painéis contextuais e integração de recursos inteligentes | Evitar interfaces conversacionais visualmente dominantes |
| Linear | Densidade controlada, sidebar alinhada, hierarquia de navegação e temas customizáveis | Não sacrificar legibilidade em nome da densidade |
| Raycast | Fluxos orientados a teclado, comandos rápidos e extensibilidade | Preservar descoberta visual para novos usuários |
| Arc Browser | Organização contextual, espaços e navegação lateral | Evitar copiar padrões específicos que não se encaixem nos fluxos do produto |
| Notion | Ênfase no conteúdo, espaço negativo e estrutura modular | Evitar excesso de áreas vazias em telas de trabalho densas |
| Cursor e ferramentas modernas de desenvolvimento | Painéis especializados, atalhos, contexto de projeto e produtividade | Não transformar toda a aplicação em uma IDE |

### 2.1 Princípios visuais propostos

- Calma visual e redução de ruído.
- Hierarquia forte entre navegação, contexto, conteúdo e ações.
- Espaço negativo intencional, sem desperdício de área útil.
- Tipografia sem serifa, legível e com escala consistente.
- Cantos arredondados moderados e consistentes.
- Superfícies em camadas, com bordas e sombras discretas.
- Cor de destaque usada para ação, foco e estado, não como decoração constante.
- Animações curtas, reativas e contextuais.
- Layout desktop-first, com adaptação para janelas menores.
- Acessibilidade, contraste, foco por teclado e redução de movimento como requisitos do sistema.

### 2.2 Navegação e composição

A composição de referência pode utilizar:

- Sidebar principal para áreas e espaços de trabalho.
- Seções agrupadas e recolhíveis, com estado selecionado inequívoco.
- Barra superior para contexto da página, navegação secundária e ações globais.
- Área central para o conteúdo e tarefas prioritárias.
- Painéis auxiliares contextuais, quando agregarem valor.
- Breadcrumbs em hierarquias profundas.
- Command palette e atalhos de teclado como caminhos complementares, não exclusivos.

Dashboards devem ser compostos por módulos configuráveis, com hierarquia e densidade coerentes. Cards não devem ser usados indiscriminadamente para envolver todo conteúdo: superfícies devem indicar agrupamento real.

## 3. Materiais, profundidade e movimento

### 3.1 Mica e Acrylic

A referência do Windows 11 distingue os materiais:

- **Mica:** material de base opaco com tonalidade sutil, adequado à superfície estrutural da janela.
- **Acrylic:** material translúcido/blur, mais apropriado a superfícies temporárias e flutuantes, como menus e popovers.
- **Solid:** superfície opaca para conteúdo que exige contraste e estabilidade.

No Lumenion, esses nomes descrevem intenções visuais. A implementação web/desktop deve avaliar a capacidade real do host e do sistema operacional. O fallback deve ser uma cor sólida semanticamente equivalente, mantendo contraste e legibilidade. Blur não pode ser requisito para compreender hierarquia ou conteúdo.

### 3.2 Elevação

Proposta de níveis semânticos:

| Nível | Uso esperado |
|---|---|
| Base | Fundo geral da janela |
| Surface | Sidebar, navegação e áreas de conteúdo |
| Raised | Cards interativos e painéis destacados |
| Overlay | Menus, popovers e diálogos |
| Modal | Diálogos que exigem atenção e bloqueiam o fluxo |

A separação deve usar prioritariamente contraste de superfície e bordas sutis. Sombras são complementares, não o único indicador de elevação.

### 3.3 Movimento

- Transições curtas e consistentes para hover, foco, seleção e abertura de painéis.
- Movimento deve explicar causa e efeito, não decorar a interface.
- Respeitar `prefers-reduced-motion` e uma preferência equivalente persistida no aplicativo.
- Evitar parallax, animações contínuas e blur animado de alto custo.
- Definir tokens de duração e curvas de movimento, em vez de valores dispersos nos componentes.

## 4. Arquitetura de tokens

A interface não deve consumir cores literais diretamente nos componentes. Deve consumir tokens semânticos resolvidos pelo tema ativo.

### 4.1 Camadas de tokens

1. **Primitivos:** paletas, escalas numéricas e valores brutos. Não são consumidos diretamente por componentes.
2. **Semânticos:** intenção visual, por exemplo fundo, superfície, texto, borda, foco e estado.
3. **De componente:** ajustes específicos quando um componente realmente precisar de semântica própria.
4. **De material:** preenchimento, opacidade, blur e fallback de superfícies.
5. **De movimento:** duração, easing e distância de transição.

Exemplos conceituais de nomes:

- Cores: `color.background.canvas`, `color.background.surface`, `color.background.overlay`, `color.text.primary`, `color.text.secondary`, `color.border.subtle`, `color.accent.primary`, `color.state.danger`.
- Tipografia: `font.family.ui`, `font.size.body`, `font.size.heading`, `font.weight.medium`, `font.lineHeight.body`.
- Espaçamento: `space.1`, `space.2`, `space.3`, `space.4`.
- Forma: `radius.control`, `radius.panel`, `radius.dialog`.
- Elevação: `elevation.raised`, `elevation.overlay`.
- Movimento: `motion.duration.fast`, `motion.duration.normal`, `motion.easing.standard`.

Os nomes são ilustrativos. A nomenclatura e escala definitivas devem ser aprovadas antes da implementação.

### 4.2 Resolução de temas

O tema deve resolver os mesmos tokens semânticos para modo claro e escuro. Componentes não devem precisar conhecer o modo ativo nem manter estilos duplicados.

Modos inicialmente previstos:

- Claro.
- Escuro.
- Sistema (acompanha preferência do sistema operacional).
- Personalizado (tema selecionado pelo usuário ou fornecido por extensão).

O modo Sistema é uma preferência de seleção; o tema resolvido continua sendo claro ou escuro. Uma extensão pode fornecer variantes para ambos os modos. Se fornecer apenas um, o host deve aplicar fallback documentado ou impedir a seleção como tema completo.

### 4.3 Geração de paletas

Pode ser avaliada geração de escalas a partir de poucas entradas controladas (cor base, destaque e contraste), preferencialmente em espaço de cor perceptualmente uniforme, como OKLCH/LCH. A geração deve ser validada para contraste e legibilidade em ambos os modos.

Não assumir que uma única cor de destaque gera automaticamente uma paleta acessível. O host deve validar ou limitar os valores finais.

## 5. Personalização visual por extensões

### 5.1 Objetivo e modelo de contribuição

Uma extensão poderá oferecer um tema completo ou uma personalização parcial. A extensão não deve substituir o motor de temas nem manipular diretamente o DOM global.

O modelo recomendado é declarativo:

1. A extensão declara metadados e contribuições de aparência em seu pacote.
2. O Extension Host verifica identidade, versão, esquema, permissões e compatibilidade.
3. O Theme Registry registra a contribuição como inativa até a escolha do usuário ou política explícita.
4. O Theme Resolver combina os valores permitidos com os tokens padrão.
5. O renderer aplica o resultado por meio de variáveis CSS controladas pelo host.
6. Ao desativar/remover a extensão ou o tema, o host restaura a resolução anterior sem deixar estilos residuais.

A extensão não ganha acesso irrestrito ao processo principal, ao DOM, ao armazenamento interno ou às APIs IPC por declarar um tema.

### 5.2 Tipos de extensão visual

| Tipo | Contribuição | Comportamento |
|---|---|---|
| Tema completo | Tokens semânticos para claro e escuro, metadados e preview | Pode ser selecionado como aparência global |
| Tema parcial | Tokens explicitamente permitidos | Herda os tokens não declarados do tema-base |
| Preset de aparência | Valores limitados, como densidade, raio ou intensidade de superfície | Modifica apenas preferências expostas pelo host |
| Pacote de assets visuais | Ícones, ilustrações ou recursos identificados | Só aparece nos pontos de extensão registrados |
| Extensão de componentes visuais | Componentes registrados em slots públicos, se futuramente suportados | Exige contrato de componente e sandbox próprios; não faz parte do tema declarativo inicial |

Tema e extensão funcional devem ser conceitos separados. Uma extensão funcional pode opcionalmente contribuir com uma aparência, mas a contribuição visual não deve habilitar automaticamente suas demais capacidades.

### 5.3 Manifesto conceitual

Exemplo ilustrativo, ainda não normativo:

```json
{
  "id": "publisher.calm-theme",
  "version": "1.0.0",
  "type": "theme",
  "displayName": "Calm",
  "compatibility": {
    "lumenion": ">=1.0.0",
    "themeSchema": 1
  },
  "contributes": {
    "themes": [
      {
        "id": "calm",
        "label": "Calm",
        "variants": {
          "light": "themes/calm.light.json",
          "dark": "themes/calm.dark.json"
        },
        "preview": "assets/preview.png"
      }
    ]
  },
  "permissions": [
    "appearance.theme.register"
  ]
}
```

O manifesto final deverá seguir o contrato geral de extensões e o sistema de permissões do Lumenion. Os nomes acima são exemplos, não nomes de permissões aprovados.

### 5.4 Payload de tema conceitual

```json
{
  "schemaVersion": 1,
  "color": {
    "background": {
      "canvas": "#F5F6F8",
      "surface": "#FFFFFF",
      "overlay": "#FFFFFF"
    },
    "text": {
      "primary": "#202124",
      "secondary": "#5F6368"
    },
    "border": {
      "subtle": "#E4E7EB"
    },
    "accent": {
      "primary": "#526B9A"
    }
  },
  "radius": {
    "control": "8px",
    "panel": "12px"
  }
}
```

O exemplo demonstra a forma declarativa. O contrato real deve preferir valores tipados e validados, limitar unidades e intervalos e definir os tokens obrigatórios. Valores desconhecidos devem gerar diagnóstico; não devem ser aplicados silenciosamente.

### 5.5 API pública conceitual

A API de extensões poderá expor operações de alto nível, por exemplo:

```ts
interface AppearanceExtensionApi {
  registerTheme(definition: ThemeDefinition): Promise<ThemeRegistration>;
  unregisterTheme(themeId: string): Promise<void>;
  getActiveTheme(): Promise<ResolvedThemeInfo>;
}
```

Este contrato é apenas ilustrativo. O mecanismo final deve respeitar a arquitetura de extensões e a decisão de IPC já documentada no projeto. Não expor uma API genérica para executar CSS ou JavaScript arbitrário como substituto do registro de temas.

### 5.6 Escopo e limites de personalização

**Permitido no modelo inicial proposto:**

- Tokens de cores semânticas.
- Tokens de tipografia dentro de fontes e pesos permitidos pelo host.
- Espaçamentos e densidade dentro de faixas definidas.
- Raios de borda.
- Elevação e intensidade de materiais dentro de limites.
- Assets visuais registrados em slots autorizados.

**Não permitido por padrão:**

- CSS global arbitrário, seletores que alcancem toda a aplicação ou regras `!important`.
- Alterar estrutura, ordem, navegação ou comportamento funcional dos componentes centrais.
- Ocultar controles de segurança, avisos, permissões ou informações essenciais.
- Injetar scripts, HTML ou handlers de eventos no renderer por meio do pacote de tema.
- Carregar fontes ou recursos remotos sem política explícita.
- Alterar estilos de outras extensões ou de áreas fora do escopo declarado.
- Acessar dados de usuário ou APIs de projeto por uma permissão de aparência.

Uma capacidade futura de CSS avançado exigiria análise separada, parser/restrições próprias, isolamento e permissões específicas. Não é requisito para a primeira versão.

### 5.7 Segurança, confiança e ciclo de vida

- Validar o pacote e o manifesto antes do registro.
- Validar versão do esquema e compatibilidade do host.
- Aplicar allowlist de tokens e validar tipo, formato, unidade e faixa.
- Limitar tamanho de arquivos, quantidade de tokens e dimensões de assets.
- Não executar código para interpretar um tema declarativo.
- Exigir consentimento/seleção explícita do usuário antes de ativar um tema de terceiros.
- Mostrar editor/publicador, nome, versão e origem antes da ativação.
- Isolar contribuições por ID de extensão e ID de tema.
- Registrar erros de validação e falhas de ativação sem interromper a inicialização da aplicação.
- Oferecer restauração imediata para o tema padrão caso a resolução falhe.
- Remover integralmente a contribuição quando a extensão for desativada, desinstalada ou revogada.
- Não tratar a permissão de registrar tema como autorização para executar outras capacidades da extensão.

### 5.8 Precedência e composição

A resolução deve ser determinística. Ordem proposta:

1. Defaults obrigatórios do produto e tokens de segurança/acessibilidade.
2. Tema-base escolhido (claro, escuro ou tema de extensão).
3. Preferências de aparência do usuário explicitamente habilitadas.
4. Ajustes parciais de extensão que o usuário selecionou e autorizou.
5. Ajustes de componente internos, sem permitir que substituam tokens de segurança.

A extensão não deve sobrescrever tokens críticos de foco, contraste mínimo, estados de erro/aviso, visibilidade de controles ou affordances essenciais. Quando duas extensões disputarem o mesmo token, o host deve impedir a composição ambígua ou aplicar uma regra explícita de prioridade definida pelo usuário; nunca depender da ordem incidental de carregamento.

Recomendação inicial: permitir apenas um tema completo ativo. Personalizações parciais devem ser opt-in, exibidas como camadas identificáveis e validadas contra o tema-base.

### 5.9 Preview, ativação e recuperação

- Exibir preview antes da ativação.
- Permitir alternar entre claro e escuro no preview.
- Oferecer botão de voltar ao tema anterior.
- Não persistir a seleção até a confirmação do usuário.
- Se um tema causar erro, contraste insuficiente ou token inválido, rejeitar a ativação e preservar o tema atual.
- Manter o tema padrão disponível mesmo sem extensões instaladas.

## 6. Integração com React e TypeScript

Direção técnica proposta, sujeita à auditoria da estrutura existente:

- Um Theme Provider central expõe tema resolvido e preferência de modo.
- O Theme Registry mantém metadados de temas disponíveis e origem da contribuição.
- O Theme Resolver valida e combina tokens.
- O renderer recebe somente valores já normalizados pelo host.
- CSS Custom Properties são geradas pelo host a partir do objeto validado.
- Componentes consomem tokens semânticos; não consultam diretamente arquivos de extensão.
- Estado persistido contém IDs e preferências, não CSS arbitrário.
- Alterações de tema atualizam a árvore visual sem recarregar a aplicação, quando tecnicamente possível.
- A ponte desktop deve manter a separação entre renderer, host e runtime de extensões.

A arquitetura concreta deve ser adaptada à estrutura de frontend, backend C#/MAUI e runtime de extensões já existente. Não criar um segundo mecanismo de extensões ou uma API paralela de IPC.

## 7. Acessibilidade e robustez

- Contraste de texto e controles verificado em claro e escuro.
- Estados de foco visíveis e consistentes.
- Navegação integral por teclado.
- Estados não comunicados apenas por cor.
- Suporte a escala de fonte e zoom.
- Respeito à redução de movimento.
- Fallback de material sem blur/transparência.
- Fallback tipográfico quando uma fonte não estiver disponível.
- Layouts utilizáveis em janelas redimensionadas.
- Testes visuais com temas extremos permitidos pelo validador.

A personalização não pode reduzir a aplicação abaixo dos requisitos mínimos de acessibilidade definidos pelo produto.

## 8. Compatibilidade e versionamento

- O contrato de tema deve ter `schemaVersion` próprio.
- A versão do manifesto da extensão e a versão do esquema de tema são independentes.
- O host deve declarar a faixa de versões suportadas.
- Migrações de tema devem ser explícitas e não destrutivas.
- Tokens removidos ou renomeados precisam de política de depreciação.
- Temas incompatíveis devem ser desativados com diagnóstico, sem impedir a abertura do Lumenion.
- Um tema deve poder ser exportado/importado sem executar código.

## 9. Decisões propostas e validações pendentes

### Propostas para validação

- [ ] Adotar tokens semânticos em camadas (primitivos, semânticos, componente, material e movimento).
- [ ] Disponibilizar claro, escuro e automático/sistema.
- [ ] Permitir tema completo e tema parcial fornecidos por extensões.
- [ ] Manter contribuições de tema declarativas, sem CSS/JS arbitrário no modelo inicial.
- [ ] Permitir somente um tema completo ativo.
- [ ] Exigir escolha explícita do usuário para ativar temas de terceiros.
- [ ] Aplicar tokens por CSS Custom Properties geradas pelo host.
- [ ] Manter fallback sólido para materiais translúcidos.
- [ ] Preservar tokens críticos de acessibilidade e segurança fora do controle de extensões.

### Questões ainda abertas

- Nomenclatura final e escala dos tokens.
- Paleta-base e cor de destaque da identidade Lumenion.
- Família tipográfica e fallback por plataforma.
- Densidade padrão e opções de densidade.
- Quais tokens poderão ser personalizados por extensão.
- Se temas parciais poderão coexistir e como resolver conflitos.
- Contrato final de manifesto, API, permissões e eventos.
- Integração exata com o runtime isolado por extensão e o mecanismo IPC já definido.
- Política para fontes e assets locais de terceiros.
- Compatibilidade com Windows, Linux e macOS, incluindo materiais nativos.

## 10. Referências consultadas

- [Fluent 2 — Design](https://fluent2.microsoft.design/get-started/design)
- [Fluent 2 — Design principles](https://fluent2.microsoft.design/design-principles)
- [Fluent 2 — Materials](https://fluent2.microsoft.design/material)
- [Microsoft Learn — Windows app design principles](https://learn.microsoft.com/en-us/windows/apps/design/design-principles)
- [Microsoft Learn — Mica material](https://learn.microsoft.com/en-us/windows/apps/design/style/mica)
- [Linear — How we redesigned the Linear UI](https://linear.app/now/how-we-redesigned-the-linear-ui)
- [Raycast](https://www.raycast.com/)
- [Arc Browser — Rethinking the web through a designer's lens](https://medium.com/design-bootcamp/arc-browser-rethinking-the-web-through-a-designers-lens-f3922ef2133e)
- [Microsoft Dev Home — Customizable widgets overview](https://sdtimes.com/microsoft/sd-times-open-source-project-of-the-week-microsoft-dev-home/)

As referências são fontes de inspiração e não implicam reprodução literal de interfaces ou adoção automática de seus contratos.

## 11. Critérios de aceite da arquitetura

- [ ] Tokens semânticos independentes de componentes e de modo de cor.
- [ ] Claro, escuro e sistema resolvem o mesmo conjunto de tokens.
- [ ] Fallback visual funcional sem Mica/Acrylic nativo.
- [ ] Extensões podem declarar temas sem executar código.
- [ ] Host valida esquema, permissões, compatibilidade e valores.
- [ ] Contribuições não alteram estrutura ou comportamento central.
- [ ] Conflitos entre temas são resolvidos deterministicamente.
- [ ] Usuário pode visualizar, ativar, desfazer e remover um tema.
- [ ] Acessibilidade e estados críticos não podem ser enfraquecidos por extensões.
- [ ] Falhas de tema não impedem inicialização nem recuperação do aplicativo.
- [ ] API e permissões são consistentes com a arquitetura geral de extensões.
- [ ] Testes cobrem temas inválidos, parciais, incompatíveis e remoção de extensão.

## 12. Próximas etapas

A sequência de documentação e implementação futura está em [TODO — Design System e temas por extensão](../roadmap/design-system-extension-theming-todo.md). A implementação permanece **Não iniciada** até que o usuário analise e valide o direcionamento visual e as decisões de arquitetura.
