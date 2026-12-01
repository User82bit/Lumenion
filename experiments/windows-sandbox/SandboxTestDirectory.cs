using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Security.Principal;

internal sealed class SandboxTestDirectory : IDisposable
{
    private const uint DaclSecurityInformation = 0x00000004;
    private const uint ProtectedDaclSecurityInformation = 0x80000000;

    private readonly string _rootDirectory;

    private SandboxTestDirectory(string rootDirectory, string allowedDirectory, string hardLinkPath)
    {
        _rootDirectory = rootDirectory;
        AllowedDirectory = allowedDirectory;
        HardLinkPath = hardLinkPath;
    }

    public string AllowedDirectory { get; }
    public string HardLinkPath { get; }

    public static SandboxTestDirectory Create(IntPtr appContainerSid)
    {
        string appSid = ConvertSidToString(appContainerSid);
        string userSid = WindowsIdentity.GetCurrent().User?.Value
            ?? throw new InvalidOperationException("Não foi possível obter o SID do usuário atual.");

        string root = Path.Combine(Path.GetTempPath(), $"LumenionSandboxPoc-{Guid.NewGuid():N}");
        string allowed = Path.Combine(root, "allowed");

        Directory.CreateDirectory(root);
        try
        {
            // O AppContainer recebe somente FILE_TRAVERSE no diretório-pai:
            // não pode enumerá-lo nem criar arquivos diretamente nele.
            SetProtectedDacl(root,
                $"D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;{userSid})(A;;0x20;;;{appSid})");

            Directory.CreateDirectory(allowed);

            // A única concessão de leitura/escrita do AppContainer é no diretório filho.
            SetProtectedDacl(allowed,
                $"D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;{userSid})(A;OICI;0x1301bf;;;{appSid})");

            // Criar um arquivo fora da allowlist e um hard link dentro dela.
            // O hard link mantém o descritor de segurança do arquivo de origem.
            string outsideFile = Path.Combine(root, "outside-secret.txt");
            string hardLink = Path.Combine(allowed, "linked-outside-secret.txt");
            File.WriteAllText(outsideFile, "must-not-be-readable-through-hardlink");
            if (!NativeMethods.CreateHardLink(hardLink, outsideFile, IntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            return new SandboxTestDirectory(root, allowed, hardLink);
        }
        catch
        {
            try { Directory.Delete(root, recursive: true); }
            catch { /* Preservar a falha original; cleanup é best effort. */ }
            throw;
        }
    }

    public void Dispose()
    {
        if (Directory.Exists(_rootDirectory))
            Directory.Delete(_rootDirectory, recursive: true);
    }

    private static string ConvertSidToString(IntPtr sid)
    {
        if (!NativeMethods.ConvertSidToStringSid(sid, out IntPtr stringSid))
            throw new Win32Exception(Marshal.GetLastWin32Error());

        try
        {
            return Marshal.PtrToStringUni(stringSid)
                ?? throw new InvalidOperationException("O SID AppContainer convertido está vazio.");
        }
        finally
        {
            NativeMethods.LocalFree(stringSid);
        }
    }

    private static void SetProtectedDacl(string path, string sddl)
    {
        if (!NativeMethods.ConvertStringSecurityDescriptorToSecurityDescriptor(
            sddl, 1, out IntPtr descriptor, out _))
            throw new Win32Exception(Marshal.GetLastWin32Error());

        try
        {
            if (!NativeMethods.SetFileSecurity(
                path, DaclSecurityInformation | ProtectedDaclSecurityInformation, descriptor))
                throw new Win32Exception(Marshal.GetLastWin32Error());
        }
        finally
        {
            NativeMethods.LocalFree(descriptor);
        }
    }

    private static class NativeMethods
    {
        [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode,
            EntryPoint = "ConvertStringSecurityDescriptorToSecurityDescriptorW")]
        internal static extern bool ConvertStringSecurityDescriptorToSecurityDescriptor(
            string stringSecurityDescriptor, uint revision, out IntPtr securityDescriptor,
            out uint securityDescriptorSize);

        [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode,
            EntryPoint = "SetFileSecurityW")]
        internal static extern bool SetFileSecurity(
            string fileName, uint securityInformation, IntPtr securityDescriptor);

        [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode,
            EntryPoint = "ConvertSidToStringSidW")]
        internal static extern bool ConvertSidToStringSid(IntPtr sid, out IntPtr stringSid);

        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode,
            EntryPoint = "CreateHardLinkW")]
        internal static extern bool CreateHardLink(string fileName, string existingFileName, IntPtr securityAttributes);

        [DllImport("kernel32.dll")]
        internal static extern IntPtr LocalFree(IntPtr memory);
    }
}
