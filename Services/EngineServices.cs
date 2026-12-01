using Microsoft.Maui.Storage;
using Microsoft.JSInterop;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
#if WINDOWS
using System.Runtime.InteropServices.WindowsRuntime;
#endif

namespace Lumenion.Services;


public sealed class ProjectDirectoryEntry
{
    public string Name { get; init; } = string.Empty;
    public string FolderPath { get; init; } = string.Empty;
    public string ScriptingMode { get; init; } = string.Empty;
}

public class EngineService
{
    [JSInvokable("AbrirSelecionadorDeArquivo")]
    internal static async Task<byte[]?> AbrirSelecionadorDeArquivo()
    {
        var opcoesDeFiltro = new PickOptions
        {
            PickerTitle = "Selecione o arquivo do Lumenion (.light)",
            FileTypes = new FilePickerFileType(new Dictionary<DevicePlatform, IEnumerable<string>>
            {
                { DevicePlatform.WinUI, new[] { ".light" } },
                { DevicePlatform.Android, new[] { "application/octet-stream" } },
                { DevicePlatform.iOS, new[] { "com.lumenion.light" } }
            })
        };

        var resultado = await FilePicker.Default.PickAsync(opcoesDeFiltro);

        if (resultado == null)
        {
            // Usuário cancelou o seletor — o JS trata null como "importação cancelada"
            return null;
        }

        // 🌟 Agora lê BYTES crus do disco, não texto — o .light é binário de verdade
        return await File.ReadAllBytesAsync(resultado.FullPath);
    }

    [JSInvokable("ExportarArquivoProjeto")]
    public static async Task<string> ExportarArquivoProjeto(string nomeArquivo, byte[] conteudo)
    {
        if (conteudo == null || conteudo.Length == 0)
        {
            throw new InvalidOperationException("Dados de exportação inválidos: conteúdo vazio.");
        }

        string resultadoTxt = "Cancelado pelo usuário";

        // Garante a execução na thread visual principal (obrigatório pros pickers nativos)
        await MainThread.InvokeOnMainThreadAsync(async () =>
        {
#if WINDOWS
            // Criando o seletor nativo do WinUI 3
            var savePicker = new Windows.Storage.Pickers.FileSavePicker();

            // 🌟 CRÍTICO para WinUI 3: Captura o ponteiro (handle) da janela ativa do MAUI
            var window = Microsoft.Maui.Controls.Application.Current?.Windows[0].Handler?.PlatformView as Microsoft.UI.Xaml.Window;
            if (window != null)
            {
                var windowHandle = WinRT.Interop.WindowNative.GetWindowHandle(window);
                WinRT.Interop.InitializeWithWindow.Initialize(savePicker, windowHandle);
            }

            savePicker.SuggestedStartLocation = Windows.Storage.Pickers.PickerLocationId.DocumentsLibrary;
            savePicker.FileTypeChoices.Add("Lumenion Light File", new System.Collections.Generic.List<string>() { ".light" });
            savePicker.SuggestedFileName = nomeArquivo;

            var arquivoAlvo = await savePicker.PickSaveFileAsync();

            if (arquivoAlvo != null)
            {
                // 🌟 Escreve BYTES crus no arquivo escolhido — nada de texto/ASCII
                await Windows.Storage.FileIO.WriteBufferAsync(arquivoAlvo, conteudo.AsBuffer());
                resultadoTxt = $"Sucesso: Arquivo salvo em {arquivoAlvo.Path}";
            }
#else
            resultadoTxt = "Plataforma não suportada nativamente para salvar arquivos.";
#endif
        });

        return resultadoTxt;
    }

    [JSInvokable("CriarPastaDoProjeto")]
    public static Task<string> CriarPastaDoProjeto(string nomeProjeto, string scriptingMode, string dimension)
    {
#if WINDOWS
        // Remove caracteres inválidos pra nome de pasta (ex: : / * ? não podem
        // estar no nome de uma pasta no Windows)
        var caracteresInvalidos = Path.GetInvalidFileNameChars();
        string nomeSanitizado = new string(nomeProjeto.Select(c => caracteresInvalidos.Contains(c) ? '_' : c).ToArray()).Trim();

        if (string.IsNullOrWhiteSpace(nomeSanitizado))
        {
            nomeSanitizado = "ProjetoSemNome";
        }

        // Projetos em C# e projetos em Lumen Script ficam em pastas separadas,
        // deixando espaço pra cada modo evoluir sem misturar estrutura de arquivos.
        string subPastaPorModo = scriptingMode == "csharp" ? "CSharp" : "LumenScript";

        string pastaBase = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments),
            "Lumenion Projects",
            subPastaPorModo,
            nomeSanitizado
        );

        // --- Estrutura comum, presente em qualquer projeto (2D ou 3D) ---
        // Inspirada no que Unity/Godot/Unreal/GameMaker já usam por padrão.
        Directory.CreateDirectory(pastaBase);
        Directory.CreateDirectory(Path.Combine(pastaBase, "Scripts"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Scenes"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Settings"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Assets"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Audio"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Fonts"));
        Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Animations"));

        if (dimension == "3D")
        {
            // 3D: modelos, materiais, texturas e shaders — como em Unity/Unreal/Godot
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Models"));
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Materials"));
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Textures"));
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Shaders"));
        }
        else
        {
            // 2D: sprites e tilesets — como em GameMaker/Construct/Godot (modo 2D)
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Sprites"));
            Directory.CreateDirectory(Path.Combine(pastaBase, "Assets", "Tilesets"));
        }

        return Task.FromResult(pastaBase);
#else
        throw new PlatformNotSupportedException("Criação de pasta de projeto ainda só é suportada no Windows.");
#endif
    }


    /// <summary>
    /// Lista somente projetos diretos das categorias CSharp e LumenScript
    /// que possuam um project.manifest. Não percorre subpastas nem segue reparse points.
    /// </summary>
    [JSInvokable("ListarProjetosNoDisco")]
    public static Task<ProjectDirectoryEntry[]> ListarProjetosNoDisco()
    {
#if WINDOWS
        var projectsRoot = Path.GetFullPath(Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments),
            "Lumenion Projects"
        ));
        if (!Directory.Exists(projectsRoot)
            || (File.GetAttributes(projectsRoot) & FileAttributes.ReparsePoint) != 0)
            return Task.FromResult(Array.Empty<ProjectDirectoryEntry>());

        var results = new List<ProjectDirectoryEntry>();
        var categories = new[]
        {
            (Folder: "CSharp", Mode: "csharp"),
            (Folder: "LumenScript", Mode: "lumen"),
        };

        foreach (var category in categories)
        {
            var categoryRoot = Path.GetFullPath(Path.Combine(projectsRoot, category.Folder));
            if (!Directory.Exists(categoryRoot)
                || (File.GetAttributes(categoryRoot) & FileAttributes.ReparsePoint) != 0)
                continue;

            try
            {
                foreach (var directoryPath in Directory.EnumerateDirectories(categoryRoot, "*", SearchOption.TopDirectoryOnly))
                {
                    try
                    {
                        var directory = new DirectoryInfo(directoryPath);
                        if ((directory.Attributes & FileAttributes.ReparsePoint) != 0)
                            continue;

                        var fullPath = Path.GetFullPath(directory.FullName);
                        if (directory.Parent == null)
                            continue;

                        var parentPath = Path.GetFullPath(directory.Parent.FullName);
                        if (!string.Equals(parentPath, categoryRoot, StringComparison.OrdinalIgnoreCase))
                            continue;

                        var manifestPath = Path.Combine(fullPath, "project.manifest");
                        if (!File.Exists(manifestPath))
                            continue;

                        var manifestAttributes = File.GetAttributes(manifestPath);
                        if ((manifestAttributes & FileAttributes.ReparsePoint) != 0)
                            continue;

                        results.Add(new ProjectDirectoryEntry
                        {
                            Name = directory.Name,
                            FolderPath = fullPath,
                            ScriptingMode = category.Mode,
                        });
                    }
                    catch (UnauthorizedAccessException)
                    {
                        // Uma pasta inacessível não impede a recuperação das demais.
                    }
                    catch (IOException)
                    {
                        // Uma pasta removida durante a enumeração é ignorada.
                    }
                }
            }
            catch (UnauthorizedAccessException)
            {
                // A categoria inacessível não impede a leitura da outra categoria.
            }
            catch (IOException)
            {
                // A categoria pode ter sido removida durante a enumeração.
            }
        }

        return Task.FromResult(results
            .OrderBy(project => project.Name, StringComparer.OrdinalIgnoreCase)
            .ToArray());
#else
        throw new PlatformNotSupportedException("A enumeração de projetos físicos ainda está disponível somente no Windows.");
#endif
    }

    private const long MaxProjectManifestBytes = 2 * 1024 * 1024;

    private static string ResolveProjectDirectory(string projectDirectory)
    {
        if (string.IsNullOrWhiteSpace(projectDirectory))
            throw new ArgumentException("O caminho do projeto é obrigatório.", nameof(projectDirectory));

        var projectsRoot = Path.GetFullPath(Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments),
            "Lumenion Projects"
        ));
        var fullPath = Path.GetFullPath(projectDirectory);
        if (!Directory.Exists(projectsRoot)
            || (File.GetAttributes(projectsRoot) & FileAttributes.ReparsePoint) != 0)
            throw new UnauthorizedAccessException("A raiz de projetos não é válida.");

        var allowedParents = new[]
        {
            Path.GetFullPath(Path.Combine(projectsRoot, "CSharp")),
            Path.GetFullPath(Path.Combine(projectsRoot, "LumenScript")),
        };
        var directoryParent = Path.GetDirectoryName(fullPath);
        if (directoryParent == null)
            throw new UnauthorizedAccessException("O caminho informado não é uma pasta válida de projeto.");

        var parentPath = Path.GetFullPath(directoryParent);
        if (!allowedParents.Any(parent => string.Equals(parent, parentPath, StringComparison.OrdinalIgnoreCase)))
            throw new UnauthorizedAccessException("O caminho informado não é uma pasta direta de projeto do Lumenion.");

        if (!Directory.Exists(parentPath)
            || (File.GetAttributes(parentPath) & FileAttributes.ReparsePoint) != 0)
            throw new UnauthorizedAccessException("A categoria de projetos não é válida.");

        if (!Directory.Exists(fullPath))
            throw new DirectoryNotFoundException("A pasta do projeto não existe.");

        if ((File.GetAttributes(fullPath) & FileAttributes.ReparsePoint) != 0)
            throw new UnauthorizedAccessException("Pastas de projeto que redirecionam para outro local não são aceitas.");

        return fullPath;
    }

    [JSInvokable("SalvarManifestoProjeto")]
    public static async Task<string> SalvarManifestoProjeto(string caminhoPasta, string manifestoJson)
    {
#if WINDOWS
        if (string.IsNullOrWhiteSpace(manifestoJson))
            throw new ArgumentException("O manifesto não pode estar vazio.", nameof(manifestoJson));

        if (Encoding.UTF8.GetByteCount(manifestoJson) > MaxProjectManifestBytes)
            throw new InvalidOperationException("O manifesto excede o limite de 2 MB.");

        using (var document = JsonDocument.Parse(manifestoJson))
        {
            if (document.RootElement.ValueKind != JsonValueKind.Object ||
                !document.RootElement.TryGetProperty("manifestVersion", out var version) ||
                version.GetInt32() != 1)
                throw new InvalidDataException("Manifesto inválido ou versão não suportada.");
        }

        var projectDirectory = ResolveProjectDirectory(caminhoPasta);
        var manifestPath = Path.Combine(projectDirectory, "project.manifest");
        var temporaryPath = manifestPath + "." + Guid.NewGuid().ToString("N") + ".tmp";

        try
        {
            await File.WriteAllTextAsync(temporaryPath, manifestoJson, new UTF8Encoding(false));
            File.Move(temporaryPath, manifestPath, true);
            return manifestPath;
        }
        finally
        {
            if (File.Exists(temporaryPath))
                File.Delete(temporaryPath);
        }
#else
        await Task.CompletedTask;
        throw new PlatformNotSupportedException("A persistência física do manifesto ainda está disponível somente no Windows.");
#endif
    }

    [JSInvokable("LerManifestoProjeto")]
    public static async Task<string?> LerManifestoProjeto(string caminhoPasta)
    {
#if WINDOWS
        var projectDirectory = ResolveProjectDirectory(caminhoPasta);
        var manifestPath = Path.Combine(projectDirectory, "project.manifest");

        if (!File.Exists(manifestPath))
            return null;

        if ((File.GetAttributes(manifestPath) & FileAttributes.ReparsePoint) != 0)
            throw new UnauthorizedAccessException("O arquivo project.manifest não pode ser um link para outro local.");

        var fileInfo = new FileInfo(manifestPath);
        if (fileInfo.Length > MaxProjectManifestBytes)
            throw new InvalidDataException("O manifesto salvo excede o limite de 2 MB.");

        var manifestoJson = await File.ReadAllTextAsync(manifestPath, Encoding.UTF8);
        using var document = JsonDocument.Parse(manifestoJson);

        if (document.RootElement.ValueKind != JsonValueKind.Object ||
            !document.RootElement.TryGetProperty("manifestVersion", out var version) ||
            version.GetInt32() != 1)
            throw new InvalidDataException("Manifesto salvo inválido ou versão não suportada.");

        return manifestoJson;
#else
        await Task.CompletedTask;
        throw new PlatformNotSupportedException("A leitura física do manifesto ainda está disponível somente no Windows.");
#endif
    }

}