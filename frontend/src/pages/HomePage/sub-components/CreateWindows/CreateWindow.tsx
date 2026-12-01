import React, { useState } from 'react';
import { IoCloseCircle } from 'react-icons/io5';
import { type ProjectConfig, type ProjectDimension, type ScriptingMode } from '../../../../services/project-store';
import { PROJECT_TEMPLATES, type ProjectTemplateId } from '../../../../services/project-templates';
import './CreateWindow.css';

type Props = {
  editingProjectId: number | null;
  selectedImage: string | null;
  InputGameName: string;
  InputInfo: string;
  config: ProjectConfig;
  toggleWindow: () => void;
  handleImageChange: (e: React.ChangeEvent<HTMLInputElement>) => void;
  updateConfig: <K extends keyof ProjectConfig>(key: K, value: ProjectConfig[K]) => void;
  applyTemplate: (templateId: ProjectTemplateId) => void;
  handleSaveProject: () => void;
  setInputGameName: (s: string) => void;
  setInputInfo: (s: string) => void;
};

const RESOLUTIONS = [
  { value: '1280x720', label: 'HD — 1280 × 720', width: 1280, height: 720 },
  { value: '1600x900', label: 'HD+ — 1600 × 900', width: 1600, height: 900 },
  { value: '1920x1080', label: 'Full HD — 1920 × 1080', width: 1920, height: 1080 },
  { value: '2560x1440', label: 'QHD — 2560 × 1440', width: 2560, height: 1440 },
  { value: '3840x2160', label: '4K — 3840 × 2160', width: 3840, height: 2160 },
];

export default function CreateWindow(props: Props) {
  const {
    editingProjectId, selectedImage, InputGameName, InputInfo, config,
    toggleWindow, handleImageChange, updateConfig, applyTemplate, handleSaveProject,
  } = props;
  const [advancedMode, setAdvancedMode] = useState(false);
  const isEditing = editingProjectId !== null;
  const templateOptions = PROJECT_TEMPLATES.filter((template) =>
    template.id === 'custom' || template.dimension === config.dimension
  );
  const currentResolution = RESOLUTIONS.find((resolution) =>
    resolution.width === config.resolutionWidth && resolution.height === config.resolutionHeight
  )?.value ?? 'custom';

  const handleResolutionPreset = (value: string) => {
    const preset = RESOLUTIONS.find((resolution) => resolution.value === value);
    if (!preset) return;
    updateConfig('resolutionWidth', preset.width);
    updateConfig('resolutionHeight', preset.height);
  };

  return (
    <>
      <header>
        <h2>{isEditing ? 'Editar projeto' : 'Criar um novo jogo'}</h2>
        <button onClick={toggleWindow} className='close-button' aria-label='Fechar janela'>
          <IoCloseCircle size={35} color="#c6c6c6" />
        </button>
      </header>

      <div className="window-body project-creator">
        <section className="creator-section creator-identity">
          <div className="creator-image">
            <img src={selectedImage || "assets/pngs/image-static.png"} width={112} height={112} alt="Capa do projeto" />
            <label className="creator-file-button">
              Escolher capa
              <input type="file" accept="image/*" onChange={handleImageChange} />
            </label>
          </div>
          <div className="main-inputs">
            <label className="creator-field">
              <span>Nome do projeto</span>
              <input
                type="text"
                maxLength={80}
                placeholder="Nome do jogo"
                value={InputGameName}
                onChange={(e) => props.setInputGameName(e.target.value)}
              />
            </label>
            <label className="creator-field">
              <span>Descrição</span>
              <input
                type="text"
                maxLength={240}
                placeholder="Descreva brevemente seu jogo"
                value={InputInfo}
                onChange={(e) => props.setInputInfo(e.target.value)}
              />
            </label>
          </div>
        </section>

        <div className="creator-toolbar">
          <div>
            <strong>Configuração do projeto</strong>
            <p>Escolha um modelo inicial e ajuste as opções disponíveis.</p>
          </div>
          <div className="creator-mode-toggle" role="group" aria-label="Nível de configuração">
            <button type="button" className={!advancedMode ? 'selected' : ''} onClick={() => setAdvancedMode(false)}>Simples</button>
            <button type="button" className={advancedMode ? 'selected' : ''} onClick={() => setAdvancedMode(true)}>Avançado</button>
          </div>
        </div>

        <section className="creator-section">
          <h3>Projeto</h3>
          <label className="creator-field">
            <span>Modelo inicial</span>
            <select
              value={config.templateId ?? 'custom'}
              onChange={(e) => applyTemplate(e.target.value as ProjectTemplateId)}
            >
              {templateOptions.map((template) => (
                <option key={template.id} value={template.id}>{template.name}</option>
              ))}
            </select>
            <small>{PROJECT_TEMPLATES.find((template) => template.id === (config.templateId ?? 'custom'))?.description}</small>
          </label>

          <div className="config-section">
            <span className="config-label">Dimensão</span>
            <div className="game-dimension-button">
              <button
                type="button"
                className={config.dimension === '2D' ? 'selected' : ''}
                disabled={isEditing}
                title={isEditing ? 'A dimensão é definida na criação e não pode ser alterada.' : undefined}
                onClick={() => applyTemplate(config.dimension === '2D' ? 'custom' : '2d-platformer')}
              >
                <img src="/assets/pngs/2d.png" width={80} alt="Projeto 2D" />
                <span>2D</span>
              </button>
              <button
                type="button"
                className={config.dimension === '3D' ? 'selected' : ''}
                disabled={isEditing}
                title={isEditing ? 'A dimensão é definida na criação e não pode ser alterada.' : undefined}
                onClick={() => applyTemplate('3d-first-person')}
              >
                <img src="/assets/pngs/3d.png" width={80} alt="Projeto 3D" />
                <span>3D</span>
              </button>
            </div>
            {isEditing && <small className="config-hint">A dimensão {config.dimension} é fixa durante toda a vida do projeto.</small>}
          </div>
        </section>

        <section className="creator-section">
          <h3>Programação</h3>
          <div className="toggle-group">
            <button
              type="button"
              className={`toggle-button ${config.scriptingMode === 'csharp' ? 'selected' : ''}`}
              onClick={() => updateConfig('scriptingMode', 'csharp' as ScriptingMode)}
            >
              C# Direto
            </button>
            <button
              type="button"
              className={`toggle-button ${config.scriptingMode === 'lumen' ? 'selected' : ''}`}
              onClick={() => updateConfig('scriptingMode', 'lumen' as ScriptingMode)}
            >
              Lumen Script
            </button>
          </div>
          <small className="config-hint">
            {config.scriptingMode === 'csharp'
              ? 'Acesso direto à programação C#.'
              : 'Linguagem simplificada do Lumenion.'}
          </small>
        </section>

        <section className="creator-section">
          <h3>Display</h3>
          <label className="creator-field">
            <span>Resolução inicial</span>
            <select value={currentResolution} onChange={(e) => handleResolutionPreset(e.target.value)}>
              {RESOLUTIONS.map((resolution) => (
                <option key={resolution.value} value={resolution.value}>{resolution.label}</option>
              ))}
              <option value="custom">Personalizada</option>
            </select>
          </label>
          <div className="config-row">
            <label className="creator-field">
              <span>Largura (px)</span>
              <input type="number" min={320} max={7680} step={1} value={config.resolutionWidth}
                onChange={(e) => updateConfig('resolutionWidth', Number(e.target.value))} />
            </label>
            <span className="config-separator">×</span>
            <label className="creator-field">
              <span>Altura (px)</span>
              <input type="number" min={200} max={4320} step={1} value={config.resolutionHeight}
                onChange={(e) => updateConfig('resolutionHeight', Number(e.target.value))} />
            </label>
          </div>
          <label className="creator-checkbox">
            <input type="checkbox" checked={config.vsync} onChange={(e) => updateConfig('vsync', e.target.checked)} />
            Sincronização vertical (VSync)
          </label>
        </section>

        {advancedMode && (
          <>
            <section className="creator-section">
              <h3>Física</h3>
              <label className="creator-field">
                <span>Gravidade</span>
                <input type="number" min={0} max={100} step="0.1" value={config.gravity}
                  onChange={(e) => updateConfig('gravity', Number(e.target.value))} />
                <small>Valor inicial da gravidade do projeto. Modelos de visão superior usam 0.</small>
              </label>
            </section>
            <section className="creator-section">
              <h3>Diagnóstico</h3>
              <label className="creator-checkbox">
                <input type="checkbox" checked={config.debugMode}
                  onChange={(e) => updateConfig('debugMode', e.target.checked)} />
                Ativar modo de depuração
              </label>
            </section>
          </>
        )}

        <button className="creator-submit" onClick={handleSaveProject}>
          {isEditing ? 'Salvar alterações' : 'Criar projeto'}
        </button>
      </div>
    </>
  );
}
