import { validateProjectManifest, type ProjectManifest } from './project-manifest';

export interface ProjectDirectoryEntry {
    name: string;
    folderPath: string;
    scriptingMode: 'csharp' | 'lumen';
}

export interface ProjectDiscoveryBridge extends ProjectManifestBridge {
    ListarProjetosNoDisco(): Promise<ProjectDirectoryEntry[]>;
}

export interface ProjectManifestBridge {
    SalvarManifestoProjeto(folderPath: string, manifestJson: string): Promise<string>;
    LerManifestoProjeto(folderPath: string): Promise<string | null>;
}

/**
 * Persiste uma cópia durável do manifesto no diretório do projeto.
 * O localStorage continua sendo o índice/cache legado até a etapa de
 * leitura e reconciliação na inicialização do Project Core.
 */
export async function persistProjectManifest(
    folderPath: string | undefined,
    manifest: ProjectManifest,
    bridge: Pick<ProjectManifestBridge, 'SalvarManifestoProjeto'>,
): Promise<string> {
    if (!folderPath) {
        throw new Error('O projeto não possui uma pasta física associada.');
    }

    if (!validateProjectManifest(manifest)) {
        throw new Error('Não é possível persistir um manifesto inválido.');
    }

    return bridge.SalvarManifestoProjeto(folderPath, JSON.stringify(manifest));
}

/** Lê e valida o manifesto físico sem substituir silenciosamente dados inválidos. */
export async function readProjectManifest(
    folderPath: string | undefined,
    bridge: ProjectManifestBridge,
): Promise<ProjectManifest | null> {
    if (!folderPath) return null;

    const raw = await bridge.LerManifestoProjeto(folderPath);
    if (raw === null) return null;

    let parsed: unknown;
    try {
        parsed = JSON.parse(raw);
    } catch {
        throw new Error('O arquivo project.manifest contém JSON inválido.');
    }

    if (!validateProjectManifest(parsed)) {
        throw new Error('O arquivo project.manifest possui estrutura ou versão não suportada.');
    }

    return parsed;
}
