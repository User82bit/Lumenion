namespace Lumenion.Services
{
    /// <summary>Resultado serializável de uma execução de comando.</summary>
    public sealed class CommandResult
    {
        public int Code { get; set; }
        public string Message { get; set; } = string.Empty;
    }

    public class ExtensionsService
    {
        public static CommandResult WriteCMD(string command)
        {
            var result = new CommandResult();
            try
            {
                var processStartInfo = new System.Diagnostics.ProcessStartInfo("cmd", "/c " + command)
                {
                    RedirectStandardOutput = true,
                    UseShellExecute = false,
                    CreateNoWindow = true,
                };
                using var process = new System.Diagnostics.Process { StartInfo = processStartInfo };
                process.Start();
                result.Message = process.StandardOutput.ReadToEnd();
                process.WaitForExit();
                result.Code = process.ExitCode;
            }
            catch (Exception exception)
            {
                result.Code = 1;
                result.Message = exception.Message;
            }

            return result;
        }
    }
}
