import { useState, useEffect, useRef } from 'react';
import { useBridge } from '../../hooks/useBridge';
import SimpleLayout from '../../components/layout/simple-layout/simple-layout';
import WindowCard from '../../components/window-card/window-card';
import './home.css';

import ConvertToFile, { type ProjectTemplate } from '../../services/convert-light-file';
import { parseLightFile } from '../../services/decompress-light-file';
import {
  type StoredProject,
  type ProjectConfig,
  defaultProjectConfig,
  getAllProjects,
} from '../../services/project-store';

import LeftBar from './sub-components/LeftBar/LeftBar';
import MainContent from './sub-components/MainContent/MainContent';
import CreateWindow from './sub-components/CreateWindows/CreateWindow';
import { saveProjectContext } from '../../services/project-core';
import { persistProjectManifest } from '../../services/project-disk-store';
import { rebuildProjectIndexFromDisk } from '../../services/project-reconciliation';
import { applyProjectTemplate, type ProjectTemplateId } from '../../services/project-templates';

type ActiveGroup = 'files' | 'extension' | null;

/**
 * Reconstrói o ProjectConfig a partir das strings "chave=valor" salvas em
 * configProje/configGame (mesmo formato escrito em handleExportProject).
 * Qualquer campo ausente ou malformado cai no valor padrão — config é
 * cosmético, então aqui vale a pena ser tolerante em vez de lançar erro
 * (diferente do parser binário estrutural, que precisa ser estrito).
 */
function configFromProject(project: ProjectTemplate): ProjectConfig {
  const defaults = defaultProjectConfig();
  const flatConfigs = [...project.configProje, ...project.configGame]
    .flatMap((entry) => entry.configs);

  const readValue = (key: string): string | undefined =>
    flatConfigs.find((c) => c.startsWith(`${key}=`))?.split('=')[1];

  const resolution = readValue('resolution');
  const [resolutionWidth, resolutionHeight] = resolution
    ? resolution.split('x').map(Number)
    : [defaults.resolutionWidth, defaults.resolutionHeight];

  const dimension = readValue('dimension');
  const scriptingMode = readValue('scriptingMode');
  const templateId = readValue('templateId');
  const validTemplateIds: ProjectTemplateId[] = ['2d-platformer', '2d-top-down', '2d-strategy', '3d-first-person', '3d-third-person', '3d-strategy', 'custom'];
  const normalizedDimension = dimension === '2D' || dimension === '3D' ? dimension : defaults.dimension;
  const requestedTemplate = validTemplateIds.includes(templateId as ProjectTemplateId)
    ? templateId as ProjectTemplateId
    : 'custom';
  const normalizedTemplate: ProjectTemplateId = (
    (requestedTemplate.startsWith('2d-') && normalizedDimension !== '2D')
    || (requestedTemplate.startsWith('3d-') && normalizedDimension !== '3D')
  ) ? 'custom' : requestedTemplate;

  return {
    dimension: normalizedDimension,
    scriptingMode: scriptingMode === 'csharp' || scriptingMode === 'lumen' ? scriptingMode : defaults.scriptingMode,
    templateId: normalizedTemplate,
    resolutionWidth: Number.isFinite(resolutionWidth) ? resolutionWidth : defaults.resolutionWidth,
    resolutionHeight: Number.isFinite(resolutionHeight) ? resolutionHeight : defaults.resolutionHeight,
    vsync: readValue('vsync') === undefined ? defaults.vsync : readValue('vsync') === 'true',
    gravity: (() => {
      const parsed = Number(readValue('gravity') ?? defaults.gravity);
      return Number.isFinite(parsed) && parsed >= 0 && parsed <= 100 ? parsed : defaults.gravity;
    })(),
    debugMode: readValue('debugMode') === 'true',
  };
}

export default function HomePage() {
  const [activeGroup, setActiveGroup] = useState<ActiveGroup>(null);
  const [getWindow, setGetWindow] = useState<boolean>(false);

  // ⚡ null = criando um projeto novo. Número = editando o projeto daquele id.
  const [editingProjectId, setEditingProjectId] = useState<number | null>(null);

  // ⚡ Estados do formulário de criação/edição
  const [selectedImage, setSelectedImage] = useState<string | null>(null);
  const [InputGameName, setInputGameName] = useState<string>('');
  const [InputInfo, setInputInfo] = useState<string>('');
  const [config, setConfig] = useState<ProjectConfig>(defaultProjectConfig());

  // ⚡ Lista de projetos, carregada do storage (persistente por id)
  const [projectsList, setProjectsList] = useState<StoredProject[]>([]);

  const { SelectLightFile, ExportLightFile, CriarPastaDoProjeto, SalvarManifestoProjeto, LerManifestoProjeto, ListarProjetosNoDisco } = useBridge();
  const manifestBridgeRef = useRef({ LerManifestoProjeto, SalvarManifestoProjeto, ListarProjetosNoDisco });
  manifestBridgeRef.current = { LerManifestoProjeto, SalvarManifestoProjeto, ListarProjetosNoDisco };

  // 📥 Reconstrói o índice a partir dos manifestos físicos e depois reconcilia registros legados.
  useEffect(() => {
    let active = true;

    const loadProjects = async () => {
      const localProjects = getAllProjects();
      setProjectsList(localProjects);

      try {
        const result = await rebuildProjectIndexFromDisk(manifestBridgeRef.current);
        if (!active) return;

        setProjectsList(result.projects);
        if (result.errors.length > 0) {
          console.warn('Alguns projetos não puderam ser reconciliados com o disco:', result.errors);
        }
      } catch (error) {
        console.error('Falha ao reconciliar projetos com o disco; mantendo o índice local:', error);
      }
    };

    void loadProjects();
    return () => { active = false; };
  }, []);

  const resetForm = () => {
    setSelectedImage(null);
    setInputGameName('');
    setInputInfo('');
    setConfig(defaultProjectConfig());
    setEditingProjectId(null);
  };

  const toggleWindow = () => {
    const nextState = !getWindow;
    setGetWindow(nextState);
    if (!nextState) {
      resetForm();
    }
  };

  const handleTradeGroup = (group: ActiveGroup) => {
    if (activeGroup === group) {
      setActiveGroup(null);
    } else {
      setActiveGroup(group);
    }
  };

  const handleOpenCreateWindow = () => {
    resetForm();
    setGetWindow(true);
  };

  const handleOpenEditWindow = (project: StoredProject) => {
    setEditingProjectId(project.id);
    setSelectedImage(project.image === 'assets/pngs/image-static.png' ? null : project.image);
    setInputGameName(project.gameName);
    setInputInfo(project.gameInfo);
    setConfig({ ...project.config, templateId: project.config.templateId ?? (project.manifest.structure.templateId as ProjectTemplateId) ?? 'custom' });
    setGetWindow(true);
  };

  const handleImportarProjeto = async () => {
    try {
      // 1. Chama o C# que abre o Explorer e lê os BYTES do arquivo .light
      const bytesDoArquivo = await SelectLightFile();

      if (bytesDoArquivo === null) {
        console.log('Importação cancelada pelo usuário.');
        return;
      }

      console.log(`Arquivo .light importado (${bytesDoArquivo.byteLength} bytes)! Decodificando...`);

      // 2. Descompacta os bytes de volta pro projeto inteiro (header + configs + metadata + scripts)
      const projetoDecodificado = parseLightFile(bytesDoArquivo);

      // 3. Persiste no storage, agora restaurando a config REAL do arquivo
      // (antes, o formato de texto antigo não guardava configProje/configGame
      // de forma recuperável, então todo import caía na config padrão)
      const configImportada = configFromProject(projetoDecodificado);
      let pastaImportada: string | undefined;

      try {
        pastaImportada = await CriarPastaDoProjeto(
          projetoDecodificado.name,
          configImportada.scriptingMode,
          configImportada.dimension,
        );
      } catch (error) {
        console.error('Não foi possível criar a pasta física do projeto importado:', error);
        alert('O projeto será importado para o índice local, mas a persistência física não está disponível nesta plataforma.');
      }

      const projetoImportado = saveProjectContext({
        id: projetoDecodificado.ProjectID,
        image: projetoDecodificado.ImgUrl || 'assets/pngs/image-static.png',
        gameName: projetoDecodificado.name,
        gameInfo: projetoDecodificado.info,
        config: configImportada,
        createdAt: Date.now(),
        ...(pastaImportada ? { folderPath: pastaImportada } : {}),
      });

      if (projetoImportado.folderPath) {
        try {
          await persistProjectManifest(projetoImportado.folderPath, projetoImportado.manifest, {
            SalvarManifestoProjeto,
          });
        } catch (error) {
          console.error('O manifesto do projeto importado não pôde ser persistido:', error);
          alert('O projeto foi importado para o índice local, mas project.manifest não pôde ser gravado no disco.');
        }
      }

      console.group('🔓 PROJETO DESCOMPACTADO COM SUCESSO!');
      console.log('ID do Projeto:', projetoImportado.id);
      console.log('Nome:', projetoImportado.gameName);
      console.log('Scripts restaurados:', projetoDecodificado.scripts.map((s) => s.path));
      console.groupEnd();

      setProjectsList((listaAtual) => [projetoImportado, ...listaAtual.filter((p) => p.id !== projetoImportado.id)]);

    } catch (error) {
      console.error('Erro ao processar a importação do arquivo:', error);
      alert('Não foi possível importar esse arquivo .light — veja o console para detalhes.');
    }
  };

  const handleExportProject = async (project: StoredProject) => {
    console.group(`🎯 [HOME EXPORT TRIGGER] Iniciando processo de exportação na UI`);
    console.log("📥 Dados do projeto clicado recebidos da lista:", project);

    try {
      const { config } = project;

      const dadosDoProjeto: ProjectTemplate = {
        ProjectID: project.id,
        ImgUrl: project.image,
        name: project.gameName,
        info: project.gameInfo,
        configProje: [
          {
            IDdirect: project.id,
            pathNavigate: "root/project",
            configs: [
              `resolution=${config.resolutionWidth}x${config.resolutionHeight}`,
              `vsync=${config.vsync}`,
            ],
          }
        ],
        configGame: [
          {
            IDdirect: project.id,
            pathNavigate: "root/game",
            configs: [
              `gravity=${config.gravity}`,
              `debugMode=${config.debugMode}`,
              `dimension=${config.dimension}`,
              `scriptingMode=${config.scriptingMode}`,
              `templateId=${config.templateId ?? project.manifest.structure.templateId}`,
            ],
          }
        ],
        // 📝 Ainda não existe editor de scripts (Fase 1/2 do roadmap), então o
        // conteúdo abaixo permanece um placeholder de exemplo até essa parte existir.
        scripts: [
          {
            IDdirect: project.id,
            path: config.scriptingMode === 'csharp' ? "src/Main.cs" : "src/main.lum",
            script:
            "class Player {\n\tint id\n\tstring name\n\tfloat speed\n\tbool isActive\n\n\tfunction start() {\n\t\tif (true) {\n\t\t\treturn true\n\t\t} else {\n\t\t\treturn false\n\t\t}\n\t}\n}"
          }
        ],
        metaData: {
          version: "1.0.0",
          lastModified: project.updatedAt,
          author: "Developer",
          targetPlatform: "desktop"
        }
      };

      console.log("🧱 Objeto estruturado do mapa Lumenion pronto para compactação:", dadosDoProjeto);

      // Executa a compressão binária real (Uint8Array, não mais texto)
      const arquivoGerado = ConvertToFile(dadosDoProjeto);

      console.group("📄 Detalhes do arquivo .light gerado na memória do React");
      console.log(`📌 Nome do Arquivo: ${arquivoGerado.fileName}`);
      console.log(`📌 Tamanho real do arquivo binário: ${arquivoGerado.content.byteLength} bytes`);
      console.groupEnd();

      console.log("🚀 Despachando bytes via Bridge IPC para o C#...");
      const resultadoBridge = await ExportLightFile(arquivoGerado.fileName, arquivoGerado.content);

      console.log("✅ Resposta de Sucesso da Bridge C#:", resultadoBridge);

    } catch (error) {
      console.error("❌ Falha crítica ao exportar o arquivo do projeto:", error);
      alert('Não foi possível exportar esse projeto — veja o console para detalhes.');
    } finally {
      console.groupEnd();
    }
  };

  const handleImageChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      const imageUrl = URL.createObjectURL(file);
      setSelectedImage(imageUrl);
    }
  };

  const updateConfig = <K extends keyof ProjectConfig>(key: K, value: ProjectConfig[K]) => {
    setConfig((current) => ({ ...current, [key]: value }));
  };

  const handleApplyTemplate = (templateId: ProjectTemplateId) => {
    setConfig((current) => applyProjectTemplate(current, templateId));
  };

  const handleSaveProject = async () => {
    if (!InputGameName.trim()) {
      alert("Por favor, digite o nome do projeto!");
      return;
    }

    if (!Number.isInteger(config.resolutionWidth) || config.resolutionWidth < 320 || config.resolutionWidth > 7680
      || !Number.isInteger(config.resolutionHeight) || config.resolutionHeight < 200 || config.resolutionHeight > 4320) {
      alert('A resolução deve estar entre 320×200 e 7680×4320 pixels, usando números inteiros.');
      return;
    }

    if (!Number.isFinite(config.gravity) || config.gravity < 0 || config.gravity > 100) {
      alert('A gravidade deve ser um número entre 0 e 100.');
      return;
    }

    const id = editingProjectId ?? Date.now();

    // Projetos legados sem pasta física recebem uma pasta na primeira edição.
    const projetoExistente = editingProjectId === null
      ? undefined
      : projectsList.find((project) => project.id === editingProjectId);
    let folderPath: string | undefined = projetoExistente?.folderPath;

    if (!folderPath) {
      try {
        folderPath = await CriarPastaDoProjeto(InputGameName, config.scriptingMode, config.dimension);
        console.log(`📁 Pasta do projeto preparada em: ${folderPath}`);
      } catch (error) {
        console.error('Não foi possível preparar a pasta física do projeto:', error);
      }
    }

    const projetoSalvo = saveProjectContext({
      id,
      image: selectedImage || "assets/pngs/image-static.png",
      gameName: InputGameName,
      gameInfo: InputInfo || "Sem informações adicionais",
      config,
      createdAt: projetoExistente?.createdAt ?? Date.now(),
      ...(folderPath ? { folderPath } : {}),
    });

    if (projetoSalvo.folderPath) {
      try {
        await persistProjectManifest(projetoSalvo.folderPath, projetoSalvo.manifest, {
          SalvarManifestoProjeto,
        });
      } catch (error) {
        console.error('O manifesto não pôde ser persistido no disco:', error);
        alert('As alterações foram salvas no índice local, mas não foi possível gravar project.manifest. Verifique a pasta e tente salvar novamente.');
      }
    } else {
      alert('O projeto foi salvo no índice local, mas ainda não possui persistência física. A bridge de arquivos não está disponível nesta plataforma.');
    }

    setProjectsList((listaAtual) => {
      const semEsse = listaAtual.filter((p) => p.id !== id);
      return [projetoSalvo, ...semEsse];
    });

    toggleWindow();
  };

  const handleOpenProject = (project: StoredProject) => {
    const nextUrl = `/editor/${project.id}`;
    window.history.pushState({}, '', nextUrl);
    window.dispatchEvent(new PopStateEvent('popstate'));
  };

  return (
    <>
    <SimpleLayout
      HeaderContent={{ isVisible: true, content: (
        <>
        <div className="home-button-group">
          <button 
            className={activeGroup === 'files' ? 'active-tab' : ''} 
            onClick={() => handleTradeGroup('files')}
          >
            Arquivos
          </button>
          <button 
            className={activeGroup === 'extension' ? 'active-tab' : ''} 
            onClick={() => handleTradeGroup('extension')}
          >
            Extensões
          </button>
        </div>
        <h2 className='title'>LUMENION</h2>
        <button id="config-button-home">Configuracões</button>
        </>
      ) }}
      LeftContent={{ isVisible: !!activeGroup, content: (
        <LeftBar
          activeGroup={activeGroup}
          handleImportarProjeto={handleImportarProjeto}
        />
      ) }}
      MainContent={{ isVisible: true, content: (
        <MainContent
          projectsList={projectsList}
          handleOpenCreateWindow={handleOpenCreateWindow}
          handleOpenEditWindow={handleOpenEditWindow}
          handleExportProject={handleExportProject}
          handleOpenProject={handleOpenProject}
        />
      ) }}
      RightContent={{ isVisible: false, content: (<></>)}}
      FooterContent={{ isVisible: false, content: (<></>) }}
    />
    {getWindow && (
      <WindowCard
        HTML={
          <CreateWindow
            editingProjectId={editingProjectId}
            selectedImage={selectedImage}
            InputGameName={InputGameName}
            InputInfo={InputInfo}
            config={config}
            toggleWindow={toggleWindow}
            handleImageChange={handleImageChange}
            updateConfig={updateConfig}
            applyTemplate={handleApplyTemplate}
            handleSaveProject={handleSaveProject}
            setInputGameName={setInputGameName}
            setInputInfo={setInputInfo}
          />
        }
      />
    )}
    </>
  );
}