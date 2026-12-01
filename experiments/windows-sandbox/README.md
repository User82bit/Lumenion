# Windows Sandbox PoC

**Status:** Em desenvolvimento — primeiro estágio de inicialização AppContainer + Job Object.  
**Escopo:** experimento isolado; não integra nem altera o aplicativo Lumenion.  
**Plataforma:** Windows 10/11 x64 (a matriz final de versões ainda precisa ser definida).

## Objetivo deste estágio

Validar a sequência nativa mínima antes de adicionar Node.js e IPC:

1. Criar/recuperar um perfil AppContainer dedicado ao PoC, sem capacidades opcionais.
2. Preparar `STARTUPINFOEX` com `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES`.
3. Criar um processo suspenso dentro do AppContainer.
4. Associar o processo a um Job Object com limite de um processo e encerramento do grupo ao fechar o handle.
5. Verificar o token AppContainer e a associação ao Job Object antes de retomar a thread primária.
6. Aguardar o processo e registrar o código de saída.

O executável padrão é `whoami.exe`, localizado no diretório System32, sem argumentos. O modo `/all` não é usado no smoke test inicial porque enumera informações adicionais do token e pode falhar por restrições que não invalidam a criação do processo.

## Pré-requisitos

- Windows 10/11.
- .NET SDK 10 instalado.
- Terminal PowerShell.
- Não executar como administrador, salvo se a política local exigir; o teste deve preferir o menor privilégio possível.

## Compilar e executar

Na raiz do repositório:

```powershell
dotnet build .\experiments\windows-sandbox\WindowsSandbox.Poc.csproj -c Release
dotnet run --project .\experiments\windows-sandbox\WindowsSandbox.Poc.csproj -c Release
```

Saída esperada em caso de sucesso:

```text
APP_CONTAINER_VERIFIED=true
JOB_OBJECT_VERIFIED=true
EXECUTABLE=C:\Windows\System32\whoami.exe
OPTIONAL_CAPABILITIES=0
CHILD_EXIT_CODE=0
```

Um erro de criação, associação, verificação ou execução deve ser tratado como falha do experimento. Não há fallback para iniciar o processo fora do AppContainer. A saída `POC_FAILED at [etapa]` identifica a chamada Win32 que falhou; quando aplicável, também informa o código nativo decimal e hexadecimal. Ao reportar uma falha, envie essa linha completa.

É possível informar outro executável e argumentos para investigação manual:

```powershell
dotnet run --project .\experiments\windows-sandbox\WindowsSandbox.Poc.csproj -c Release -- "C:\caminho\programa.exe" "--argumento"
```

Esse recurso não concede permissões adicionais. Um executável inacessível ao AppContainer deve falhar; não ampliar ACLs automaticamente para fazê-lo funcionar.

## Validação do Node.js e teste inicial de libuv

A execução manual em Windows confirmou `node.exe --version` dentro do AppContainer, com `APP_CONTAINER_VERIFIED=true`, `JOB_OBJECT_VERIFIED=true`, `OPTIONAL_CAPABILITIES=0` e `CHILD_EXIT_CODE=0`. O CI também executa esse teste. A etapa seguinte adiciona um teste de timer do Node.js para exercitar o event loop do libuv sem conceder acesso a filesystem, rede ou IPC.

Para repetir localmente, localize o executável no PowerShell e passe o caminho como primeiro argumento:

```powershell
$nodePath = (Get-Command node.exe).Source
dotnet run --project .\\experiments\\windows-sandbox\\WindowsSandbox.Poc.csproj -c Release -- "$nodePath" --version
dotnet run --project .\\experiments\\windows-sandbox\\WindowsSandbox.Poc.csproj -c Release -- "$nodePath" -e "setTimeout(() => process.exit(0), 10)"
```

O teste de timer é executado com `node.exe -e "setTimeout(() => process.exit(0), 10)"`. Ele verifica inicialização do runtime e execução de um callback temporizado pelo event loop do libuv. O launcher deve registrar `APP_CONTAINER_VERIFIED=true`, `JOB_OBJECT_VERIFIED=true`, `OPTIONAL_CAPABILITIES=0` e `CHILD_EXIT_CODE=0`. O launcher preserva os argumentos individuais usando quoting compatível com a linha de comando do Windows. Se houver falha, preserve a linha `POC_FAILED at [...]` completa.

## Teste negativo: isolamento do perfil do usuário

O CI executa um teste Node.js que tenta listar o diretório indicado por `USERPROFILE` dentro do AppContainer. O teste só considera sucesso quando a operação é negada pelo Windows com `EACCES` ou `EPERM`. Se a listagem for permitida, o processo termina com código 1; erros inesperados ou ausência de `USERPROFILE` terminam com código 2. O teste não lê nem altera arquivos pessoais: tenta apenas enumerar a raiz do perfil.

Para repetir manualmente no PowerShell:

```powershell
$nodePath = (Get-Command node.exe).Source
$script = "const fs=require('node:fs/promises');const p=process.env.USERPROFILE;if(!p)process.exit(2);fs.readdir(p).then(()=>process.exit(1),e=>process.exit(e.code==='EACCES'||e.code==='EPERM'?0:2));"
dotnet run --project .\\experiments\\windows-sandbox\\WindowsSandbox.Poc.csproj -c Release -- "$nodePath" -e $script
```

O resultado esperado é `CHILD_EXIT_CODE=0`, junto das verificações AppContainer e Job Object. Isso comprova somente a negação da enumeração do diretório raiz do perfil nesse ambiente; não substitui uma matriz de testes de caminhos, arquivos, links simbólicos, diretórios conhecidos e outras identidades.

## Allowlist explícita de filesystem

O modo experimental `--filesystem-allowlist` cria uma raiz temporária exclusiva para o teste e aplica DACLs protegidas, sem herdar permissões amplas:

- O usuário que executa o PoC e o SYSTEM mantêm controle total para criação e limpeza.
- O SID do AppContainer recebe somente travessia no diretório-pai, sem permissão de listar ou criar arquivos nele.
- O SID do AppContainer recebe Modify somente no subdiretório `allowed`.
- O Node.js deve criar, ler e enumerar um arquivo dentro de `allowed`.
- O Node.js também deve falhar ao enumerar o diretório-pai e ao gravar um arquivo fora de `allowed`.
- O diretório temporário é removido pelo processo host após a execução, inclusive quando o processo filho falha.

O CI executa essa validação no Windows. Para repetir manualmente no PowerShell:

```powershell
$nodePath = (Get-Command node.exe).Source
$script = "const fs=require('node:fs/promises'),path=require('node:path');const p=process.argv[1];(async()=>{if(!p)process.exit(2);const f=path.join(p,'probe.txt');await fs.writeFile(f,'sandbox-ok');if(await fs.readFile(f,'utf8')!=='sandbox-ok')process.exit(3);if(!(await fs.readdir(p)).includes('probe.txt'))process.exit(4);for(const op of [()=>fs.readdir(path.dirname(p)),()=>fs.writeFile(path.join(path.dirname(p),'outside.txt'),'blocked')]){try{await op();process.exit(5)}catch(e){if(e.code!=='EACCES'&&e.code!=='EPERM')process.exit(6)}}})().catch(()=>process.exit(7));"
dotnet run --project .\\experiments\\windows-sandbox\\WindowsSandbox.Poc.csproj -c Release -- --filesystem-allowlist "$nodePath" -e $script
```

Códigos de saída do script: `0` sucesso; `2` argumento ausente; `3` leitura divergente; `4` arquivo não enumerado; `5` operação fora da allowlist permitida; `6` erro inesperado na operação negativa; `7` falha inesperada na sequência. O launcher continua exigindo `APP_CONTAINER_VERIFIED=true`, `JOB_OBJECT_VERIFIED=true`, `OPTIONAL_CAPABILITIES=0` e `CHILD_EXIT_CODE=0`.

A ACL é criada para o SID exato do perfil AppContainer usado pelo PoC. Esta validação cobre somente as operações e os diretórios testados; não comprova isolamento geral de todos os caminhos, reparse points, hard links ou APIs de filesystem.

## Teste negativo: hard link para arquivo fora da allowlist

A etapa seguinte prepara um arquivo fora do diretório `allowed` e cria, pelo processo host, um hard link para ele dentro do diretório autorizado. O Node.js deve conseguir acessar os arquivos criados dentro da allowlist, mas deve receber `EACCES` ou `EPERM` ao tentar ler o hard link. Isso verifica que a permissão do diretório de destino não substitui a DACL do objeto de arquivo original.

O fixture é criado no mesmo volume do diretório temporário, condição necessária para hard links no Windows. O helper falha fechado se não conseguir criar o hard link; não ignora o teste nem amplia a ACL do arquivo de origem.

Esta validação não cobre symbolic links, junctions, mount points, reparse points em geral ou outras técnicas de redirecionamento de caminho.

## Diagnóstico: criação e vida útil de processos descendentes

A primeira versão do diagnóstico observava o evento `spawn` e encerrava imediatamente o processo filho. Isso não é suficiente para concluir que o filho conseguiu executar: no Windows, a criação pode retornar um handle antes de o sistema concluir a associação do descendente ao Job Object e aplicar o limite de processos ativos.

A documentação da Microsoft estabelece que processos criados por um membro de um Job Object são associados ao mesmo Job por padrão, salvo configuração de breakaway. Também documenta que, se a associação exceder `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`, o processo é encerrado e a associação falha. Portanto, o evento `spawn` isolado não é critério de aprovação nem prova de escape do Job Object.

O diagnóstico atualizado mantém o filho vivo por cinco segundos e aguarda o evento `exit`, sem chamar `child.kill()`. O filho termina voluntariamente com código 42 se conseguir permanecer ativo durante todo o intervalo. O processo pai codifica o resultado no exit code observado pelo launcher:

| Exit code do processo Node.js pai | Interpretação |
|---:|---|
| 1 | Filho permaneceu ativo por cinco segundos e terminou voluntariamente com código 42; possível falha de enforcement |
| 2 | Filho terminou com sinal; requer investigação |
| 10–21 | Evento `error`, conforme tabela abaixo |
| 50–250 | Filho terminou com código 0–200; valor codificado como 50 + código do filho |
| 99 | Erro desconhecido ou código de saída fora da faixa diagnóstica |

Mapeamento dos erros do evento `error`:

| Exit code do processo Node.js pai | `error.code` |
|---:|---|
| 10 | EACCES |
| 11 | EPERM |
| 12 | EAGAIN |
| 13 | UNKNOWN |
| 14 | EINVAL |
| 15 | ENOENT |
| 16 | EMFILE |
| 17 | ENFILE |
| 18 | ENOSYS |
| 19 | ENOTSUP |
| 20 | EPIPE |
| 21 | ECONNREFUSED |

O launcher também consulta `QueryInformationJobObject(JobObjectBasicAccountingInformation)` enquanto o processo principal está ativo e registra:

- `JOB_ACTIVE_PROCESSES_MAX`: maior quantidade de processos simultaneamente ativos observada no Job durante o teste.
- `JOB_TOTAL_TERMINATED_PROCESSES`: maior contador de processos terminados pelo Job observado durante o teste.

Interpretação inicial:
- Filho permanece ativo por cinco segundos, pai termina com código 1 e contador de processos terminados não aumenta: investigar se o descendente escapou do Job.
- Contador de processos terminados aumenta: compatível com aplicação do limite, mas correlacionar com a saída do filho e a contagem ativa.
- Contagem ativa máxima maior que 1: revisar a configuração efetiva do limite e a associação dos processos.

A amostragem é periódica e pode não capturar eventos muito breves; o contador cumulativo de processos terminados complementa a amostragem. A evidência deve ser correlacionada com o exit code do filho e não substitui a validação da configuração efetiva do Job.

O resultado local `CHILD_EXIT_CODE=15` corresponde a `ENOENT` no mapeamento Node.js. Isso indica que o Node/libuv reportou caminho ou executável não encontrado; não equivale a uma recusa confirmada pelo limite de processos. A diferença entre instalações de Node no runner e na máquina local exige investigar ACLs e acessibilidade do executável antes de comparar os resultados.

O diagnóstico continua investigativo: nenhum resultado diferente de uma evidência confirmada deve ser tratado automaticamente como bloqueio correto.

## Limitações conhecidas deste estágio

- O teste de timer comprova apenas um callback temporizado do event loop; não valida filesystem, IPC, rede, processos descendentes ou compatibilidade completa do libuv.
- Ainda não implementa Restricted Token adicional.
- Ainda não configura redirecionamento de stdout/stderr.
- Ainda não mede quotas de CPU/memória nem testa todas as formas de criação de processos descendentes; há um teste específico de negação pelo limite de um processo do Job Object.
- Ainda não valida bloqueio de rede, arquivos do usuário, credenciais, dispositivos ou Named Pipes.
- O perfil AppContainer é persistente no Windows e o PoC não o remove automaticamente.
- A implementação de P/Invoke é experimental e precisa de revisão de ABI, arquitetura x64/ARM64 e tratamento de erros antes de qualquer reutilização.
- Compilar em CI não comprova o comportamento real das APIs de segurança. A execução deve ocorrer em runner Windows ou máquina de teste isolada.

## Próximos estágios

1. Executar o primeiro estágio em Windows e registrar versão do SO, arquitetura, SDK e saída completa.
2. Testar execução do Node.js fixado pelo projeto dentro do AppContainer sem capacidades opcionais.
3. Investigar ACL mínima para leitura/execução do runtime sem ampliar acesso a arquivos do usuário.
4. Executar e revisar o teste de allowlist explícita de filesystem; depois ampliar testes negativos de caminhos, links, rede, processos filhos e acesso cruzado.
5. Adicionar Restricted Token e avaliar compatibilidade com o modelo de Job Object.
6. Prototipar Named Pipes com ACL restritiva, handshake e validação PID/instância.
7. Fazer revisão de segurança antes de considerar qualquer código reutilizável pelo Host.

## Segurança

Este projeto não deve ser usado para executar extensões de produção. O PoC não constitui sandbox completo, não é certificado e não protege contra vulnerabilidades no Windows/kernel ou no próprio launcher. Nunca executar pacotes desconhecidos fora de uma VM ou ambiente descartável durante os testes.


### Leitura de volta da configuração e accounting do Job Object

A etapa de diagnóstico consulta a configuração efetiva do Job com `QueryInformationJobObject(JobObjectExtendedLimitInformation)` e consulta os contadores imediatamente após a associação do processo, ainda suspenso. São registrados:

- `JOB_ACTIVE_PROCESS_LIMIT_EFFECTIVE`: limite ativo efetivamente lido de volta do Job.
- `JOB_LIMIT_FLAGS_EFFECTIVE`: flags efetivas do Job em hexadecimal.
- `JOB_TOTAL_PROCESSES_AT_ASSIGN`, `JOB_ACTIVE_PROCESSES_AT_ASSIGN` e `JOB_TERMINATED_PROCESSES_AT_ASSIGN`: contadores observados depois de `AssignProcessToJobObject` e antes de `ResumeThread`.

O processo principal já deve estar contabilizado no Job nesse ponto. Se os contadores continuarem zerados, a telemetria/accounting precisa ser corrigida antes de interpretar qualquer tentativa de criação de descendente. Se o limite efetivo não for 1 ou as flags não incluírem `JOB_OBJECT_LIMIT_ACTIVE_PROCESS`, investigar a configuração antes de alterar a política. Nenhuma permissão ou limite é alterado por esta instrumentação.


### Contagem cumulativa de processos associados ao Job

O accounting também registra `JOB_TOTAL_PROCESSES_MAX` e `JOB_TOTAL_PROCESSES_FINAL`, além de `JOB_ACTIVE_PROCESSES_FINAL`. Diferentemente de `ActiveProcesses`, que pode não observar um descendente de vida curta durante a amostragem, `TotalProcesses` é cumulativo para processos associados ao Job.

Interpretação do accounting, conforme a documentação oficial da Microsoft:

- `TotalProcesses` conta tentativas de associação ao Job durante sua vida útil e também é incrementado quando uma associação falha por violação de limite. Portanto, valor 2, isoladamente, **não prova** que o descendente permaneceu associado ao Job.
- `ActiveProcesses` é incrementado durante a tentativa de associação e pode ser temporariamente incrementado mesmo quando ela falha por limite; a amostragem periódica pode não observar esse pico.
- `TotalTerminatedProcesses` conta processos encerrados devido a violação de limite, não todas as saídas normais.
- A conclusão exige correlacionar o exit code do filho, o contador de encerramentos por limite e uma observação enquanto o filho ainda está ativo. A próxima validação deve manter o descendente vivo por vários segundos e, idealmente, consultar sua presença na lista de PIDs do Job com `JobObjectBasicProcessIdList`.

Na execução manual de 2026-12-01, `TotalProcesses=2`, `ActiveProcessesMax=1`, `TotalTerminatedProcesses=0` e o filho terminou normalmente. Isso comprova a execução do filho e uma segunda tentativa/associação contabilizada, mas ainda não permite afirmar se a associação foi aceita ou recusada pelo limite. A política de limite permanece sob investigação.

A instrumentação não altera flags, limites, ACLs ou capabilities.


### Observação de PIDs efetivamente presentes no Job Object

Para complementar o accounting, o launcher consulta `QueryInformationJobObject(JobObjectBasicProcessIdList)` (classe `JobObjectBasicProcessIdList`) a cada 50 ms enquanto o processo principal está ativo. O buffer é ampliado quando a API informa `ERROR_INSUFFICIENT_BUFFER` ou quando a quantidade atribuída excede a quantidade retornada.

Saídas adicionadas:

- `JOB_PROCESS_IDS_MAX_COUNT`: maior quantidade de PIDs retornada em uma consulta durante a execução.
- `JOB_PROCESS_IDS_SEEN`: união dos PIDs observados ao longo das consultas.
- `JOB_DESCENDANT_PID_OBSERVED`: indica se algum PID diferente do processo principal apareceu na lista do Job.
- `JOB_PROCESS_IDS_FINAL_COUNT` e `JOB_PROCESS_IDS_FINAL`: lista retornada após o processo principal terminar; normalmente pode estar vazia nesse momento.

O CI mantém um processo Node.js descendente por até cinco segundos, mas encerra o processo pai com sucesso tanto no evento `error` quanto no evento `exit`. Essa etapa é diagnóstica: o resultado é interpretado pelos PIDs observados e pelos contadores do Job, não pelo exit code do processo principal. Se `JOB_DESCENDANT_PID_OBSERVED=true`, há evidência direta de que o PID esteve na lista do Job durante uma amostra. Se for `false`, isso não prova por si só que a associação foi recusada: correlacionar com os contadores e a duração do descendente.

A consulta é uma fotografia instantânea; um processo muito breve ainda pode não ser observado. O teste de cinco segundos reduz essa possibilidade. Nenhuma configuração de limite, flag, ACL, capability ou permissão é alterada por essa instrumentação.


## Diagnóstico explícito do limite de processos do Job Object

O modo `--job-assignment-probe` cria um segundo processo com o mesmo token AppContainer, suspenso e fora do Job, enquanto o processo principal já ocupa o limite ativo configurado. Em seguida tenta associá-lo explicitamente ao mesmo Job Object usando `AssignProcessToJobObject`.

```powershell
$nodePath = (Get-Command node.exe).Source
dotnet run --project .\\experiments\\windows-sandbox\\WindowsSandbox.Poc.csproj -c Release -- --job-assignment-probe `"$nodePath`" -e `"process.exit(0)`"
```

O segundo processo nunca é retomado e é encerrado pelo launcher antes de continuar o teste principal. A saída registra o retorno da associação, o erro Win32 (capturado imediatamente quando a chamada falha), a resposta de `IsProcessInJob` e a presença do PID na lista do Job.

Este teste isola a associação explícita e não substitui o teste de criação automática de descendentes via Node/libuv. Um erro diferente de limite excedido deve ser tratado como inconclusivo, sem ampliar permissões.
