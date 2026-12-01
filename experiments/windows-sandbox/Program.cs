using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;

internal static class Program
{
    private const string ProfileName = "Lumenion.Sandbox.Poc";
    private const uint CreateSuspended = 0x00000004;
    private const uint ExtendedStartupInfoPresent = 0x00080000;
    private const uint CreateNoWindow = 0x08000000;
    private const uint JobObjectLimitActiveProcess = 0x00000008;
    private const uint JobObjectLimitKillOnJobClose = 0x00002000;
    private const int ProcThreadAttributeSecurityCapabilities = 0x00020009;
    private const int TokenIsAppContainer = 29;
    private const uint TokenQuery = 0x0008;
    private const uint WaitObject0 = 0;
    private const uint WaitTimeout = 258;
    private const int JobObjectBasicAccountingInformation = 1;
    private const int JobObjectBasicProcessIdList = 3;
    private const int JobObjectExtendedLimitInformation = 9;
    private const int ErrorAlreadyExistsHResult = unchecked((int)0x800700B7);
    private static string CurrentStage = "startup";

    public static int Main(string[] args)
    {
        if (!OperatingSystem.IsWindows())
        {
            Console.Error.WriteLine("Este PoC só pode ser executado no Windows.");
            return 2;
        }

        bool filesystemAllowlistTest = args.Length > 0 && args[0] == "--filesystem-allowlist";
        bool jobAssignmentProbeTest = args.Length > 0 && args[0] == "--job-assignment-probe";
        int argumentOffset = filesystemAllowlistTest || jobAssignmentProbeTest ? 1 : 0;
        if (filesystemAllowlistTest && args.Length < 4)
        {
            Console.Error.WriteLine("Uso: --filesystem-allowlist <executável> <argumentos...>");
            return 2;
        }

        string executable = args.Length > argumentOffset
            ? Path.GetFullPath(args[argumentOffset])
            : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.System), "whoami.exe");
        string arguments = args.Length > argumentOffset + 1
            ? string.Join(" ", args.Skip(argumentOffset + 1).Select(QuoteWindowsArgument))
            : string.Empty;

        if (!File.Exists(executable))
        {
            Console.Error.WriteLine($"Executável não encontrado: {executable}");
            return 2;
        }

        try
        {
            RunInAppContainer(executable, arguments, filesystemAllowlistTest, jobAssignmentProbeTest);
            return 0;
        }
        catch (Exception exception)
        {
            string nativeCode = exception is Win32Exception win32 ? $" (Win32={win32.NativeErrorCode}, 0x{win32.NativeErrorCode:X8})" : string.Empty;
            Console.Error.WriteLine($"POC_FAILED at [{CurrentStage}]: {exception.GetType().Name}{nativeCode}: {exception.Message}");
            return 1;
        }
    }

    private static JOBOBJECT_BASIC_ACCOUNTING_INFORMATION QueryJobAccounting(IntPtr job)
    {
        int size = Marshal.SizeOf<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>();
        IntPtr buffer = Marshal.AllocHGlobal(size);
        try
        {
            CurrentStage = "QueryInformationJobObject";
            if (!NativeMethods.QueryInformationJobObject(
                job, JobObjectBasicAccountingInformation, buffer, (uint)size, IntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            return Marshal.PtrToStructure<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(buffer);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    private static ulong[] QueryJobProcessIds(IntPtr job)
    {
        const int headerSize = sizeof(uint) * 2;
        int capacity = 16;

        for (int attempt = 0; attempt < 8; attempt++)
        {
            int size = checked(headerSize + capacity * IntPtr.Size);
            IntPtr buffer = Marshal.AllocHGlobal(size);
            try
            {
                CurrentStage = "QueryInformationJobObject(BasicProcessIdList)";
                if (!NativeMethods.QueryInformationJobObject(job, JobObjectBasicProcessIdList, buffer, (uint)size, IntPtr.Zero))
                {
                    int error = Marshal.GetLastWin32Error();
                    if (error == 122)
                    {
                        capacity = checked(capacity * 2);
                        continue;
                    }
                    throw new Win32Exception(error);
                }

                uint assignedCount = unchecked((uint)Marshal.ReadInt32(buffer, 0));
                uint returnedCount = unchecked((uint)Marshal.ReadInt32(buffer, sizeof(uint)));
                if (returnedCount > capacity)
                    throw new InvalidOperationException("O Job Object retornou mais PIDs do que a capacidade do buffer.");
                if (assignedCount > returnedCount)
                {
                    capacity = checked(Math.Max(capacity * 2, (int)assignedCount));
                    continue;
                }

                var processIds = new ulong[returnedCount];
                for (int index = 0; index < processIds.Length; index++)
                {
                    IntPtr processIdPointer = Marshal.ReadIntPtr(buffer, headerSize + index * IntPtr.Size);
                    processIds[index] = unchecked((ulong)processIdPointer.ToInt64());
                }
                return processIds;
            }
            finally
            {
                Marshal.FreeHGlobal(buffer);
            }
        }

        throw new InvalidOperationException("Não foi possível obter uma lista estável de PIDs do Job Object após ampliar o buffer.");
    }

    private static JOBOBJECT_EXTENDED_LIMIT_INFORMATION QueryJobLimits(IntPtr job)
    {
        int size = Marshal.SizeOf<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>();
        IntPtr buffer = Marshal.AllocHGlobal(size);
        try
        {
            CurrentStage = "QueryInformationJobObject(ExtendedLimitInformation)";
            if (!NativeMethods.QueryInformationJobObject(
                job, JobObjectExtendedLimitInformation, buffer, (uint)size, IntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            return Marshal.PtrToStructure<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(buffer);
        }
        finally
        {
            Marshal.FreeHGlobal(buffer);
        }
    }

    private static string QuoteWindowsArgument(string argument)
    {
        if (argument.Length > 0 && !argument.Any(char.IsWhiteSpace) && !argument.Contains('"'))
            return argument;

        var result = new StringBuilder(argument.Length + 2);
        result.Append('"');
        int backslashes = 0;

        foreach (char character in argument)
        {
            if (character == '\\')
            {
                backslashes++;
                continue;
            }

            if (character == '"')
            {
                result.Append('\\', backslashes * 2 + 1);
                result.Append('"');
                backslashes = 0;
                continue;
            }

            result.Append('\\', backslashes);
            result.Append(character);
            backslashes = 0;
        }

        result.Append('\\', backslashes * 2);
        result.Append('"');
        return result.ToString();
    }


    private static void ProbeSecondJobAssignment(
        IntPtr job, string executable, string commandLine, string? workingDirectory,
        ref STARTUPINFOEX startupInfo)
    {
        PROCESS_INFORMATION secondProcess = default;
        bool assigned = false;
        int assignmentError = 0;
        bool secondProcessInJob = false;
        bool secondPidInJobList = false;
        uint secondExitCode = uint.MaxValue;

        try
        {
            CurrentStage = "CreateProcessW(second suspended process)";
            if (!NativeMethods.CreateProcess(
                executable, new StringBuilder(commandLine),
                IntPtr.Zero, IntPtr.Zero, false,
                CreateSuspended | ExtendedStartupInfoPresent | CreateNoWindow,
                IntPtr.Zero, workingDirectory, ref startupInfo, out secondProcess))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "AssignProcessToJobObject(second process)";
            assigned = NativeMethods.AssignProcessToJobObject(job, secondProcess.Process);
            if (!assigned)
                assignmentError = Marshal.GetLastWin32Error();

            CurrentStage = "IsProcessInJob(second process)";
            if (!NativeMethods.IsProcessInJob(secondProcess.Process, job, out secondProcessInJob))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "QueryInformationJobObject(second process membership)";
            secondPidInJobList = QueryJobProcessIds(job).Contains(secondProcess.ProcessId);

            // Never resume the probe process. Terminate it before the primary
            // process is resumed, even if the unexpected assignment succeeds.
            CurrentStage = "TerminateProcess(second suspended process)";
            if (!NativeMethods.TerminateProcess(secondProcess.Process, 0))
            {
                int terminateError = Marshal.GetLastWin32Error();
                if (NativeMethods.WaitForSingleObject(secondProcess.Process, 5_000) != WaitObject0)
                    throw new Win32Exception(terminateError);
            }

            CurrentStage = "WaitForSingleObject(second process)";
            if (NativeMethods.WaitForSingleObject(secondProcess.Process, 5_000) != WaitObject0)
                throw new TimeoutException("O processo de diagnóstico não terminou após TerminateProcess.");

            CurrentStage = "GetExitCodeProcess(second process)";
            if (!NativeMethods.GetExitCodeProcess(secondProcess.Process, out secondExitCode))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            Console.WriteLine($"JOB_SECOND_ASSIGNMENT_SUCCEEDED={assigned.ToString().ToLowerInvariant()}");
            Console.WriteLine($"JOB_SECOND_ASSIGNMENT_WIN32_ERROR={assignmentError}");
            Console.WriteLine($"JOB_SECOND_PROCESS_IN_JOB={secondProcessInJob.ToString().ToLowerInvariant()}");
            Console.WriteLine($"JOB_SECOND_PID_IN_JOB_LIST={secondPidInJobList.ToString().ToLowerInvariant()}");
            Console.WriteLine($"JOB_SECOND_PROCESS_EXIT_CODE={secondExitCode}");
        }
        finally
        {
            if (secondProcess.Process != IntPtr.Zero)
            {
                NativeMethods.TerminateProcess(secondProcess.Process, 0);
                NativeMethods.WaitForSingleObject(secondProcess.Process, 5_000);
            }
            if (secondProcess.Thread != IntPtr.Zero)
                NativeMethods.CloseHandle(secondProcess.Thread);
            if (secondProcess.Process != IntPtr.Zero)
                NativeMethods.CloseHandle(secondProcess.Process);
        }
    }

    private static void RunInAppContainer(string executable, string arguments, bool filesystemAllowlistTest, bool jobAssignmentProbeTest)
    {
        IntPtr appContainerSid = IntPtr.Zero;
        SandboxTestDirectory? testDirectory = null;
        IntPtr attributeList = IntPtr.Zero;
        IntPtr securityCapabilitiesPtr = IntPtr.Zero;
        IntPtr job = IntPtr.Zero;
        PROCESS_INFORMATION processInfo = default;
        bool processFinished = false;

        try
        {
            CurrentStage = "CreateAppContainerProfile";
            int hr = NativeMethods.CreateAppContainerProfile(
                ProfileName, "Lumenion Sandbox PoC",
                "Perfil experimental sem capacidades opcionais.",
                IntPtr.Zero, 0, out appContainerSid);

            if (hr == ErrorAlreadyExistsHResult)
            {
                CurrentStage = "DeriveAppContainerSidFromAppContainerName";
                Marshal.ThrowExceptionForHR(NativeMethods.DeriveAppContainerSidFromAppContainerName(ProfileName, out appContainerSid));
            }
            else
                Marshal.ThrowExceptionForHR(hr);

            if (filesystemAllowlistTest)
            {
                CurrentStage = "CreateFilesystemAllowlist";
                testDirectory = SandboxTestDirectory.Create(appContainerSid);
                arguments = $"{arguments} {QuoteWindowsArgument(testDirectory.AllowedDirectory)} {QuoteWindowsArgument(testDirectory.HardLinkPath)}";
            }

            SECURITY_CAPABILITIES securityCapabilities = new()
            {
                AppContainerSid = appContainerSid,
                Capabilities = IntPtr.Zero,
                CapabilityCount = 0,
                Reserved = 0
            };
            securityCapabilitiesPtr = Marshal.AllocHGlobal(Marshal.SizeOf<SECURITY_CAPABILITIES>());
            Marshal.StructureToPtr(securityCapabilities, securityCapabilitiesPtr, false);

            nuint attributeListSize = 0;
            CurrentStage = "InitializeProcThreadAttributeList-size-probe";
            bool probeSucceeded = NativeMethods.InitializeProcThreadAttributeList(IntPtr.Zero, 1, 0, ref attributeListSize);
            int probeError = Marshal.GetLastWin32Error();
            if (probeSucceeded || probeError != 122 || attributeListSize == 0)
                throw new InvalidOperationException($"A consulta de tamanho do attribute list retornou resultado inesperado (success={probeSucceeded}, error={probeError}, size={attributeListSize}).");

            attributeList = Marshal.AllocHGlobal(checked((int)attributeListSize));
            CurrentStage = "InitializeProcThreadAttributeList-initialize";
            if (!NativeMethods.InitializeProcThreadAttributeList(attributeList, 1, 0, ref attributeListSize))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "UpdateProcThreadAttribute";
            if (!NativeMethods.UpdateProcThreadAttribute(
                attributeList, 0, (IntPtr)ProcThreadAttributeSecurityCapabilities,
                securityCapabilitiesPtr, (nuint)Marshal.SizeOf<SECURITY_CAPABILITIES>(),
                IntPtr.Zero, IntPtr.Zero))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "CreateJobObject";
            job = NativeMethods.CreateJobObject(IntPtr.Zero, null);
            if (job == IntPtr.Zero)
                throw new Win32Exception(Marshal.GetLastWin32Error());

            JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits = new();
            limits.BasicLimitInformation.LimitFlags =
                JobObjectLimitActiveProcess | JobObjectLimitKillOnJobClose;
            limits.BasicLimitInformation.ActiveProcessLimit = 1;

            IntPtr limitsPtr = Marshal.AllocHGlobal(Marshal.SizeOf<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>());
            try
            {
                Marshal.StructureToPtr(limits, limitsPtr, false);
                CurrentStage = "SetInformationJobObject";
                if (!NativeMethods.SetInformationJobObject(job, 9, limitsPtr,
                    (uint)Marshal.SizeOf<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()))
                    throw new Win32Exception(Marshal.GetLastWin32Error());
            }
            finally
            {
                Marshal.FreeHGlobal(limitsPtr);
            }

            STARTUPINFOEX startupInfo = new()
            {
                StartupInfo = new STARTUPINFO
                {
                    Cb = Marshal.SizeOf<STARTUPINFOEX>(),
                    Desktop = string.Empty
                },
                AttributeList = attributeList
            };

            string commandLine = $"{QuoteWindowsArgument(executable)} {arguments}".Trim();
            string? workingDirectory = Path.GetDirectoryName(executable);

            CurrentStage = "CreateProcessW";
            if (!NativeMethods.CreateProcess(
                executable, new StringBuilder(commandLine),
                IntPtr.Zero, IntPtr.Zero, false,
                CreateSuspended | ExtendedStartupInfoPresent | CreateNoWindow,
                IntPtr.Zero, workingDirectory, ref startupInfo, out processInfo))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "AssignProcessToJobObject";
            if (!NativeMethods.AssignProcessToJobObject(job, processInfo.Process))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "IsProcessInJob";
            if (!NativeMethods.IsProcessInJob(processInfo.Process, job, out bool inJob) || !inJob)
                throw new InvalidOperationException("O processo não foi confirmado dentro do Job Object.");

            CurrentStage = "OpenProcessToken";
            if (!NativeMethods.OpenProcessToken(processInfo.Process, TokenQuery, out IntPtr token))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            try
            {
                CurrentStage = "GetTokenInformation(TokenIsAppContainer)";
                if (!NativeMethods.GetTokenInformation(token, TokenIsAppContainer,
                    out int isAppContainer, sizeof(int), out _))
                    throw new Win32Exception(Marshal.GetLastWin32Error());

                if (isAppContainer != 1)
                    throw new InvalidOperationException("O token do processo não foi identificado como AppContainer.");
            }
            finally
            {
                NativeMethods.CloseHandle(token);
            }

            Console.WriteLine("APP_CONTAINER_VERIFIED=true");
            Console.WriteLine("JOB_OBJECT_VERIFIED=true");
            Console.WriteLine($"EXECUTABLE={executable}");
            Console.WriteLine("OPTIONAL_CAPABILITIES=0");

            if (jobAssignmentProbeTest)
                ProbeSecondJobAssignment(job, executable, commandLine, workingDirectory, ref startupInfo);

            // Read back the effective Job configuration and accounting while the
            // assigned process is still suspended. This also validates that the
            // accounting query observes the launcher process itself.
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION effectiveLimits = QueryJobLimits(job);
            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION assignedAccounting = QueryJobAccounting(job);
            Console.WriteLine($"JOB_ACTIVE_PROCESS_LIMIT_EFFECTIVE={effectiveLimits.BasicLimitInformation.ActiveProcessLimit}");
            Console.WriteLine($"JOB_LIMIT_FLAGS_EFFECTIVE=0x{effectiveLimits.BasicLimitInformation.LimitFlags:X8}");
            Console.WriteLine($"JOB_TOTAL_PROCESSES_AT_ASSIGN={assignedAccounting.TotalProcesses}");
            Console.WriteLine($"JOB_ACTIVE_PROCESSES_AT_ASSIGN={assignedAccounting.ActiveProcesses}");
            Console.WriteLine($"JOB_TERMINATED_PROCESSES_AT_ASSIGN={assignedAccounting.TotalTerminatedProcesses}");

            CurrentStage = "ResumeThread";
            if (NativeMethods.ResumeThread(processInfo.Thread) == uint.MaxValue)
                throw new Win32Exception(Marshal.GetLastWin32Error());

            CurrentStage = "WaitForSingleObject";
            uint maxActiveProcesses = assignedAccounting.ActiveProcesses;
            uint maxTotalProcesses = assignedAccounting.TotalProcesses;
            uint maxTerminatedProcesses = assignedAccounting.TotalTerminatedProcesses;
            int elapsedMilliseconds = 0;
            var observedProcessIds = new HashSet<ulong> { processInfo.ProcessId };
            int maxProcessIdCount = 1;
            while (true)
            {
                uint waitResult = NativeMethods.WaitForSingleObject(processInfo.Process, 50);

                CurrentStage = "QueryInformationJobObject";
                JOBOBJECT_BASIC_ACCOUNTING_INFORMATION accounting = QueryJobAccounting(job);
                maxActiveProcesses = Math.Max(maxActiveProcesses, accounting.ActiveProcesses);
                maxTotalProcesses = Math.Max(maxTotalProcesses, accounting.TotalProcesses);
                maxTerminatedProcesses = Math.Max(maxTerminatedProcesses, accounting.TotalTerminatedProcesses);

                ulong[] currentProcessIds = QueryJobProcessIds(job);
                maxProcessIdCount = Math.Max(maxProcessIdCount, currentProcessIds.Length);
                foreach (ulong processId in currentProcessIds)
                    observedProcessIds.Add(processId);

                if (waitResult == WaitObject0)
                {
                    processFinished = true;
                    break;
                }

                if (waitResult != WaitTimeout)
                    throw new Win32Exception(Marshal.GetLastWin32Error());

                elapsedMilliseconds += 100;
                if (elapsedMilliseconds >= 30_000)
                {
                    NativeMethods.TerminateJobObject(job, 124);
                    NativeMethods.WaitForSingleObject(processInfo.Process, 5_000);
                    processFinished = true;
                    throw new TimeoutException("O processo excedeu 30 segundos e o Job Object foi encerrado.");
                }
            }

            JOBOBJECT_BASIC_ACCOUNTING_INFORMATION finalAccounting = QueryJobAccounting(job);
            maxActiveProcesses = Math.Max(maxActiveProcesses, finalAccounting.ActiveProcesses);
            maxTotalProcesses = Math.Max(maxTotalProcesses, finalAccounting.TotalProcesses);
            maxTerminatedProcesses = Math.Max(maxTerminatedProcesses, finalAccounting.TotalTerminatedProcesses);
            Console.WriteLine($"JOB_ACTIVE_PROCESSES_MAX={maxActiveProcesses}");
            Console.WriteLine($"JOB_TOTAL_PROCESSES_MAX={maxTotalProcesses}");
            Console.WriteLine($"JOB_TOTAL_PROCESSES_FINAL={finalAccounting.TotalProcesses}");
            Console.WriteLine($"JOB_ACTIVE_PROCESSES_FINAL={finalAccounting.ActiveProcesses}");
            Console.WriteLine($"JOB_TOTAL_TERMINATED_PROCESSES={maxTerminatedProcesses}");
            ulong[] finalProcessIds = QueryJobProcessIds(job);
            Console.WriteLine($"JOB_PROCESS_IDS_MAX_COUNT={maxProcessIdCount}");
            Console.WriteLine($"JOB_PROCESS_IDS_SEEN={string.Join(",", observedProcessIds.OrderBy(processId => processId))}");
            Console.WriteLine($"JOB_DESCENDANT_PID_OBSERVED={observedProcessIds.Any(processId => processId != processInfo.ProcessId).ToString().ToLowerInvariant()}");
            Console.WriteLine($"JOB_PROCESS_IDS_FINAL_COUNT={finalProcessIds.Length}");
            Console.WriteLine($"JOB_PROCESS_IDS_FINAL={string.Join(",", finalProcessIds)}");

            CurrentStage = "GetExitCodeProcess";
            if (!NativeMethods.GetExitCodeProcess(processInfo.Process, out uint exitCode))
                throw new Win32Exception(Marshal.GetLastWin32Error());

            Console.WriteLine($"CHILD_EXIT_CODE={exitCode}");
            if (exitCode != 0)
                throw new InvalidOperationException($"O processo de teste terminou com código {exitCode}.");
        }
        finally
        {
            if (processInfo.Process != IntPtr.Zero && !processFinished)
            {
                NativeMethods.TerminateProcess(processInfo.Process, 1);
                NativeMethods.WaitForSingleObject(processInfo.Process, 5_000);
            }
            if (processInfo.Thread != IntPtr.Zero)
                NativeMethods.CloseHandle(processInfo.Thread);
            if (processInfo.Process != IntPtr.Zero)
                NativeMethods.CloseHandle(processInfo.Process);
            if (job != IntPtr.Zero)
                NativeMethods.CloseHandle(job);
            if (attributeList != IntPtr.Zero)
                NativeMethods.DeleteProcThreadAttributeList(attributeList);
            if (securityCapabilitiesPtr != IntPtr.Zero)
                Marshal.FreeHGlobal(securityCapabilitiesPtr);
            try
            {
                testDirectory?.Dispose();
            }
            finally
            {
                if (appContainerSid != IntPtr.Zero)
                    NativeMethods.FreeSid(appContainerSid);
            }
        }
    }
}

[StructLayout(LayoutKind.Sequential)]
internal struct SECURITY_CAPABILITIES
{
    public IntPtr AppContainerSid;
    public IntPtr Capabilities;
    public uint CapabilityCount;
    public uint Reserved;
}

[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
internal struct STARTUPINFO
{
    public int Cb;
    public string? Reserved;
    public string? Desktop;
    public string? Title;
    public uint X;
    public uint Y;
    public uint XSize;
    public uint YSize;
    public uint XCountChars;
    public uint YCountChars;
    public uint FillAttribute;
    public uint Flags;
    public ushort ShowWindow;
    public ushort Reserved2;
    public IntPtr Reserved2Pointer;
    public IntPtr StdInput;
    public IntPtr StdOutput;
    public IntPtr StdError;
}

[StructLayout(LayoutKind.Sequential)]
internal struct STARTUPINFOEX
{
    public STARTUPINFO StartupInfo;
    public IntPtr AttributeList;
}

[StructLayout(LayoutKind.Sequential)]
internal struct PROCESS_INFORMATION
{
    public IntPtr Process;
    public IntPtr Thread;
    public uint ProcessId;
    public uint ThreadId;
}

[StructLayout(LayoutKind.Sequential)]
internal struct JOBOBJECT_BASIC_ACCOUNTING_INFORMATION
{
    public long TotalUserTime;
    public long TotalKernelTime;
    public long ThisPeriodTotalUserTime;
    public long ThisPeriodTotalKernelTime;
    public uint TotalPageFaultCount;
    public uint TotalProcesses;
    public uint ActiveProcesses;
    public uint TotalTerminatedProcesses;
}

[StructLayout(LayoutKind.Sequential)]
internal struct JOBOBJECT_BASIC_LIMIT_INFORMATION
{
    public long PerProcessUserTimeLimit;
    public long PerJobUserTimeLimit;
    public uint LimitFlags;
    public UIntPtr MinimumWorkingSetSize;
    public UIntPtr MaximumWorkingSetSize;
    public uint ActiveProcessLimit;
    public UIntPtr Affinity;
    public uint PriorityClass;
    public uint SchedulingClass;
}

[StructLayout(LayoutKind.Sequential)]
internal struct IO_COUNTERS
{
    public ulong ReadOperationCount;
    public ulong WriteOperationCount;
    public ulong OtherOperationCount;
    public ulong ReadTransferCount;
    public ulong WriteTransferCount;
    public ulong OtherTransferCount;
}

[StructLayout(LayoutKind.Sequential)]
internal struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION
{
    public JOBOBJECT_BASIC_LIMIT_INFORMATION BasicLimitInformation;
    public IO_COUNTERS IoInfo;
    public UIntPtr ProcessMemoryLimit;
    public UIntPtr JobMemoryLimit;
    public UIntPtr PeakProcessMemoryUsed;
    public UIntPtr PeakJobMemoryUsed;
}

internal static class NativeMethods
{
    [DllImport("userenv.dll", CharSet = CharSet.Unicode)]
    internal static extern int CreateAppContainerProfile(
        string appContainerName, string displayName, string description,
        IntPtr capabilities, uint capabilityCount, out IntPtr appContainerSid);

    [DllImport("userenv.dll", CharSet = CharSet.Unicode)]
    internal static extern int DeriveAppContainerSidFromAppContainerName(
        string appContainerName, out IntPtr appContainerSid);

    [DllImport("advapi32.dll", SetLastError = true)]
    internal static extern bool OpenProcessToken(IntPtr process, uint desiredAccess, out IntPtr token);

    [DllImport("advapi32.dll", SetLastError = true)]
    internal static extern bool GetTokenInformation(
        IntPtr token, int tokenInformationClass, out int tokenInformation,
        int tokenInformationLength, out int returnLength);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    internal static extern IntPtr CreateJobObject(IntPtr jobAttributes, string? name);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool QueryInformationJobObject(
        IntPtr job, int informationClass, IntPtr information, uint informationLength, IntPtr returnLength);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool SetInformationJobObject(
        IntPtr job, int informationClass, IntPtr information, uint informationLength);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    internal static extern bool CreateProcess(
        string applicationName, StringBuilder commandLine,
        IntPtr processAttributes, IntPtr threadAttributes, bool inheritHandles,
        uint creationFlags, IntPtr environment, string? currentDirectory,
        ref STARTUPINFOEX startupInfo, out PROCESS_INFORMATION processInformation);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern uint ResumeThread(IntPtr thread);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool GetExitCodeProcess(IntPtr process, out uint exitCode);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool TerminateJobObject(IntPtr job, uint exitCode);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool TerminateProcess(IntPtr process, uint exitCode);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool InitializeProcThreadAttributeList(
        IntPtr attributeList, int attributeCount, int flags, ref nuint size);

    [DllImport("kernel32.dll", SetLastError = true)]
    internal static extern bool UpdateProcThreadAttribute(
        IntPtr attributeList, uint flags, IntPtr attribute, IntPtr value,
        nuint size, IntPtr previousValue, IntPtr returnSize);

    [DllImport("kernel32.dll")]
    internal static extern void DeleteProcThreadAttributeList(IntPtr attributeList);

    [DllImport("advapi32.dll")]
    internal static extern IntPtr FreeSid(IntPtr sid);
}
