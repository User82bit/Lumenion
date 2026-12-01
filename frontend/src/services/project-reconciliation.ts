import {
    getAllProjects,
    attachProjectFolderPath,
    getProject,
    replaceProjectFromManifest,
    restoreProjectFromManifest,
    type StoredProject,
} from './project-store';
import {
    persistProjectManifest,
    readProjectManifest,
    type ProjectDiscoveryBridge,
    type ProjectManifestBridge,
} from './project-disk-store';

export interface ProjectReconciliationResult {
    projects: StoredProject[];
    restoredFromDisk: number[];
    writtenToDisk: number[];
    skipped: number[];
    errors: Array<{ projectId: number; message: string }>;
}

/**
 * Reconcilia os projetos já conhecidos pelo índice local com seus manifestos
 * físicos. O timestamp do manifesto decide conflitos: o lado mais recente
 * prevalece. Se o arquivo ainda não existe, migra o registro local para disco.
 *
 * Projetos sem pasta (ou em plataformas sem bridge) permanecem no índice,
 * sem serem apagados ou tratados como sincronizados.
 */
export async function reconcileProjectsWithDisk(
    bridge: ProjectManifestBridge,
): Promise<ProjectReconciliationResult> {
    const restoredFromDisk: number[] = [];
    const writtenToDisk: number[] = [];
    const skipped: number[] = [];
    const errors: ProjectReconciliationResult['errors'] = [];

    for (const project of getAllProjects()) {
        if (!project.folderPath) {
            skipped.push(project.id);
            continue;
        }

        try {
            const diskManifest = await readProjectManifest(project.folderPath, bridge);

            if (!diskManifest) {
                await persistProjectManifest(project.folderPath, project.manifest, bridge);
                writtenToDisk.push(project.id);
                continue;
            }

            if (diskManifest.identity.id !== String(project.id)) {
                throw new Error('O ID do manifesto físico não corresponde ao registro local.');
            }

            const latestLocalProject = getProject(project.id) ?? project;
            const diskUpdatedAt = diskManifest.identity.updatedAt;
            const localUpdatedAt = latestLocalProject.manifest.identity.updatedAt;

            if (diskUpdatedAt >= localUpdatedAt) {
                replaceProjectFromManifest(project.id, diskManifest);
                restoredFromDisk.push(project.id);
            } else {
                await persistProjectManifest(latestLocalProject.folderPath, latestLocalProject.manifest, bridge);
                writtenToDisk.push(project.id);
            }
        } catch (error) {
            errors.push({
                projectId: project.id,
                message: error instanceof Error ? error.message : 'Falha desconhecida na reconciliação.',
            });
        }
    }

    return {
        projects: getAllProjects(),
        restoredFromDisk,
        writtenToDisk,
        skipped,
        errors,
    };
}


/**
 * Reconstrói o índice usando os diretórios físicos como ponto de partida.
 * Manifestos com IDs duplicados ou conflitantes são ignorados e reportados;
 * nenhum diretório é escolhido arbitrariamente.
 */
export async function rebuildProjectIndexFromDisk(
    bridge: ProjectDiscoveryBridge,
): Promise<ProjectReconciliationResult> {
    const restoredFromDisk: number[] = [];
    const writtenToDisk: number[] = [];
    const skipped: number[] = [];
    const errors: ProjectReconciliationResult['errors'] = [];

    const directories = await bridge.ListarProjetosNoDisco();
    const manifestsById = new Map<string, Array<{ folderPath: string; scriptingMode: 'csharp' | 'lumen'; manifest: NonNullable<Awaited<ReturnType<typeof readProjectManifest>>> }>>();

    for (const directory of directories) {
        try {
            const manifest = await readProjectManifest(directory.folderPath, bridge);
            if (!manifest) {
                skipped.push(-1);
                continue;
            }
            const entries = manifestsById.get(manifest.identity.id) ?? [];
            entries.push({ folderPath: directory.folderPath, scriptingMode: directory.scriptingMode, manifest });
            manifestsById.set(manifest.identity.id, entries);
        } catch (error) {
            errors.push({
                projectId: -1,
                message: `Não foi possível ler o manifesto em "${directory.folderPath}": ${error instanceof Error ? error.message : 'erro desconhecido'}`,
            });
        }
    }

    for (const [manifestId, entries] of manifestsById) {
        const parsedId = Number(manifestId);
        const projectId = Number.isSafeInteger(parsedId) && parsedId > 0 ? parsedId : -1;

        if (entries.length !== 1) {
            errors.push({
                projectId,
                message: 'Mais de uma pasta física contém manifesto com o mesmo ID; recuperação ignorada para evitar colisão.',
            });
            continue;
        }

        const { folderPath, scriptingMode, manifest } = entries[0];
        if (projectId < 1 || String(projectId) !== manifestId) {
            errors.push({ projectId: -1, message: `O manifesto em "${folderPath}" contém um ID inválido.` });
            continue;
        }

        try {
            if (manifest.structure.scriptingMode !== scriptingMode) {
                throw new Error('O modo de programação do manifesto não corresponde à categoria da pasta física.');
            }

            const localProject = getProject(projectId);
            if (localProject?.folderPath
                && localProject.folderPath.toLowerCase() !== folderPath.toLowerCase()) {
                throw new Error('O ID já está associado a outra pasta física no índice local.');
            }

            if (localProject && localProject.manifest.identity.updatedAt > manifest.identity.updatedAt) {
                const attached = localProject.folderPath
                    ? localProject
                    : attachProjectFolderPath(projectId, folderPath);
                await persistProjectManifest(folderPath, attached.manifest, bridge);
                writtenToDisk.push(projectId);
            } else {
                restoreProjectFromManifest(manifest, folderPath);
                restoredFromDisk.push(projectId);
            }
        } catch (error) {
            errors.push({
                projectId,
                message: error instanceof Error ? error.message : 'Falha desconhecida ao restaurar projeto.',
            });
        }
    }

    // Também migra projetos conhecidos cujo diretório existe, mas ainda não
    // possui manifesto (eles não aparecem na enumeração filtrada acima).
    const reconciled = await reconcileProjectsWithDisk(bridge);

    return {
        projects: reconciled.projects,
        restoredFromDisk: [...new Set([...restoredFromDisk, ...reconciled.restoredFromDisk])],
        writtenToDisk: [...new Set([...writtenToDisk, ...reconciled.writtenToDisk])],
        skipped: [...new Set([...skipped, ...reconciled.skipped])],
        errors: [...errors, ...reconciled.errors],
    };
}
