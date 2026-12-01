import type { ProjectConfig, ProjectDimension } from './project-store';

export type ProjectTemplateId =
    | '2d-platformer'
    | '2d-top-down'
    | '2d-strategy'
    | '3d-first-person'
    | '3d-third-person'
    | '3d-strategy'
    | 'custom';

export interface ProjectTemplateDefinition {
    id: ProjectTemplateId;
    name: string;
    description: string;
    dimension: ProjectDimension;
    defaults: Pick<ProjectConfig, 'resolutionWidth' | 'resolutionHeight' | 'gravity' | 'vsync'>;
}

export const PROJECT_TEMPLATES: ProjectTemplateDefinition[] = [
    {
        id: '2d-platformer',
        name: 'Plataforma 2D',
        description: 'Base para jogos de plataforma com gravidade.',
        dimension: '2D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 9.8, vsync: true },
    },
    {
        id: '2d-top-down',
        name: 'Visão superior 2D',
        description: 'Base para jogos vistos de cima, sem gravidade vertical padrão.',
        dimension: '2D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 0, vsync: true },
    },
    {
        id: '2d-strategy',
        name: 'Estratégia 2D',
        description: 'Base para jogos de estratégia e gerenciamento em 2D.',
        dimension: '2D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 0, vsync: true },
    },
    {
        id: '3d-first-person',
        name: 'Primeira pessoa 3D',
        description: 'Base para experiências 3D em primeira pessoa.',
        dimension: '3D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 9.8, vsync: true },
    },
    {
        id: '3d-third-person',
        name: 'Terceira pessoa 3D',
        description: 'Base para experiências 3D em terceira pessoa.',
        dimension: '3D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 9.8, vsync: true },
    },
    {
        id: '3d-strategy',
        name: 'Estratégia 3D',
        description: 'Base para jogos de estratégia e gerenciamento em 3D.',
        dimension: '3D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 0, vsync: true },
    },
    {
        id: 'custom',
        name: 'Personalizado',
        description: 'Comece com valores neutros e configure manualmente.',
        dimension: '2D',
        defaults: { resolutionWidth: 1920, resolutionHeight: 1080, gravity: 9.8, vsync: true },
    },
];

export function getProjectTemplate(id: ProjectTemplateId): ProjectTemplateDefinition {
    return PROJECT_TEMPLATES.find((template) => template.id === id) ?? PROJECT_TEMPLATES[PROJECT_TEMPLATES.length - 1];
}

export function applyProjectTemplate(
    current: ProjectConfig,
    templateId: ProjectTemplateId,
): ProjectConfig {
    const template = getProjectTemplate(templateId);
    return {
        ...current,
        templateId,
        dimension: templateId === 'custom' ? current.dimension : template.dimension,
        ...template.defaults,
    };
}
