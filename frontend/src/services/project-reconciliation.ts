import {
    getAllProjects,
    getProject,
    replaceProjectFromManifest,
    type StoredProject,
} from './project-store';
import {
    persistProjectManifest,
    readProjectManifest,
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
