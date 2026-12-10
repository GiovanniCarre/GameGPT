param(
    [switch]$Watch,
    [int]$OwnerPid,
    [long]$OwnerStarted,
    [string]$SessionDirectory,
    # Le lanceur n'ouvre plus d'onglet : -Browser le reactive, -NoBrowser reste accepte.
    [switch]$Browser,
    [switch]$NoBrowser,
    [switch]$Headless
)

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$composeFile = Join-Path $projectRoot 'compose.yaml'
$composeArgs = @('compose', '--project-name', 'gamegpt', '--project-directory', $projectRoot, '--file', $composeFile)
$dockerPath = (Get-Command docker.exe -ErrorAction SilentlyContinue).Source

function Test-PortFree([int]$Port) {
    # A port is free when nothing listens on it and a local listener can take it.
    if (Get-NetTCPConnection -State Listen -LocalPort $Port -ErrorAction SilentlyContinue) { return $false }
    $listener = $null
    try {
        $listener = New-Object System.Net.Sockets.TcpListener([System.Net.IPAddress]::Loopback, $Port)
        $listener.ExclusiveAddressUse = $true
        $listener.Start()
        return $true
    } catch { return $false }
    finally { if ($listener) { $listener.Stop() } }
}

function Get-RunningGamePort {
    # Port of a GameGPT container left running, to reuse it instead of opening another one.
    if (-not $dockerPath) { return $null }
    $previousPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $mapping = & $dockerPath @($composeArgs + @('port', 'atlas', '80')) 2>$null | Select-Object -First 1
        if ($LASTEXITCODE -eq 0 -and "$mapping" -match ':(\d+)\s*$') { return $Matches[1] }
    } catch { } finally { $ErrorActionPreference = $previousPreference }
    return $null
}

function Select-GamePort {
    # Explicit GAMEGPT_PORT wins; otherwise reuse the running game, else the first free port from 8090.
    if ($env:GAMEGPT_PORT) { return $env:GAMEGPT_PORT }
    $running = Get-RunningGamePort
    if ($running) { return $running }
    foreach ($candidate in 8090..8199) { if (Test-PortFree $candidate) { return "$candidate" } }
    throw 'Aucun port libre entre 8090 et 8199. Definissez GAMEGPT_PORT.'
}

# The watchdog inherits GAMEGPT_PORT from the launcher, so both use the same port.
if ($Watch) { $gamePort = $env:GAMEGPT_PORT } else { $gamePort = $null }
$gameUrl = "http://127.0.0.1:$gamePort/"

function Invoke-Docker([string[]]$DockerArguments) {
    $previousPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & $dockerPath @DockerArguments
        $result = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previousPreference }
    if ($result -ne 0) { throw "Docker a echoue (code $result)." }
}

function Save-AndStop {
    # Persist the latest complete hour before stopping the native engine.
    try {
        Invoke-RestMethod "${gameUrl}api/game/control" -Method Post -ContentType 'application/json' -Body '{"action":"pause"}' -TimeoutSec 35 | Out-Null
    } catch { Write-Warning 'Sauvegarde finale non confirmee. Le dernier fichier sauvegarde est conserve.' }
    Invoke-Docker ($composeArgs + @('stop', '--timeout', '10', 'atlas', 'engine'))
}

if ($Watch) {
    # A separate hidden process survives closing the launcher's console.
    # It owns the lock until shutdown completes, including during startup.
    $lock = New-Object System.Threading.Mutex($false, 'Local\GameGPT.Launcher.8080')
    $ownsLock = $false
    $owner = $null
    function Publish-Status([string]$Value) {
        $temporaryPath = Join-Path $SessionDirectory 'ready.tmp'
        $readyPath = Join-Path $SessionDirectory 'ready.json'
        $statusJson = @{status=$Value; owner_pid=$OwnerPid; watchdog_pid=$PID} | ConvertTo-Json -Compress
        [System.IO.File]::WriteAllText($temporaryPath, $statusJson)
        [System.IO.File]::Move($temporaryPath, $readyPath)
    }
    try {
        try { $ownsLock = $lock.WaitOne(0) }
        catch [System.Threading.AbandonedMutexException] { $ownsLock = $true }
        if (-not $ownsLock) {
            Publish-Status 'already_running'
            exit 0
        }
        $owner = [System.Diagnostics.Process]::GetProcessById($OwnerPid)
        if ($owner.StartTime.ToUniversalTime().Ticks -ne $OwnerStarted) { throw 'Le lanceur a deja quitte.' }
        Publish-Status 'armed'
        $stopPath = Join-Path $SessionDirectory 'stop'
        while (-not (Test-Path -LiteralPath $stopPath) -and -not $owner.WaitForExit(500)) { }
        Save-AndStop
        [System.IO.File]::WriteAllText((Join-Path $SessionDirectory 'stopped'), 'ok')
    } catch {
        Write-Error -ErrorAction Continue $_
        if ($ownsLock) {
            try { Save-AndStop } catch { Write-Error -ErrorAction Continue $_ }
        }
        exit 1
    } finally {
        if ($owner) { $owner.Dispose() }
        if ($ownsLock) { $lock.ReleaseMutex() }
        $lock.Dispose()
    }
    exit 0
}

function Test-DockerReady {
    $previousPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & $dockerPath info --format '{{.ServerVersion}}' *> $null
        return $LASTEXITCODE -eq 0
    } finally { $ErrorActionPreference = $previousPreference }
}

$watchdog = $null
$armed = $false
$exitCode = 0
try {
    if (-not $dockerPath) { throw 'Docker Desktop est introuvable. Installez-le pour lancer GameGPT.' }
    if (-not (Test-DockerReady)) {
        $desktopPath = Join-Path $env:ProgramFiles 'Docker\Docker\Docker Desktop.exe'
        if (-not (Test-Path -LiteralPath $desktopPath)) { throw 'Ouvrez Docker Desktop puis relancez GameGPT.' }
        Write-Host 'Demarrage de Docker Desktop...'
        Start-Process -FilePath $desktopPath -WindowStyle Hidden
        $deadline = (Get-Date).AddSeconds(120)
        while (-not (Test-DockerReady)) {
            if ((Get-Date) -ge $deadline) { throw 'Docker Desktop ne repond pas. Verifiez son demarrage puis relancez GameGPT.' }
            Start-Sleep -Seconds 2
        }
    }

    # Docker Compose and the watchdog both read the chosen port from the environment.
    $gamePort = Select-GamePort
    $env:GAMEGPT_PORT = $gamePort
    $gameUrl = "http://127.0.0.1:$gamePort/"
    Write-Host "Port du jeu : $gamePort"

    $sessionId = [guid]::NewGuid().ToString('N')
    $SessionDirectory = Join-Path $projectRoot ".game\launcher\$sessionId"
    New-Item -ItemType Directory -Path $SessionDirectory -Force | Out-Null
    $ownerProcess = [System.Diagnostics.Process]::GetCurrentProcess()
    $startTicks = $ownerProcess.StartTime.ToUniversalTime().Ticks
    $powershellPath = Join-Path $PSHOME 'powershell.exe'
    $watchArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $PSCommandPath + '"'), '-Watch', '-OwnerPid', "$PID", '-OwnerStarted', "$startTicks", '-SessionDirectory', ('"' + $SessionDirectory + '"'))
    $watchdog = Start-Process -FilePath $powershellPath -ArgumentList $watchArgs -WindowStyle Hidden -RedirectStandardOutput (Join-Path $SessionDirectory 'watch.log') -RedirectStandardError (Join-Path $SessionDirectory 'watch-error.log') -PassThru
    $readyPath = Join-Path $SessionDirectory 'ready.json'
    $deadline = (Get-Date).AddSeconds(15)
    while (-not (Test-Path -LiteralPath $readyPath)) {
        if ($watchdog.HasExited -or (Get-Date) -ge $deadline) { throw "La surveillance de fermeture n'a pas demarre. Voir $SessionDirectory." }
        Start-Sleep -Milliseconds 100
    }
    $status = Get-Content -LiteralPath $readyPath -Raw | ConvertFrom-Json
    if ($status.status -eq 'already_running') {
        Write-Host 'GameGPT est deja lance. Gardez sa premiere fenetre ouverte.'
        Write-Host "Adresse du jeu : $gameUrl" -ForegroundColor Green
        if ($Browser -and -not $NoBrowser) { Start-Process $gameUrl }
    } else {
        $armed = $true
        Write-Host ''
        Write-Host 'GAMEGPT - DEMARRAGE LOCAL' -ForegroundColor Yellow
        Write-Host 'Fermer cette fenetre arrete le jeu et conserve la sauvegarde.'
        Write-Host ''
        # Regenerate the lightened borders (under a second) before the image copies public/data.
        # Optional: without Node.js or project dependencies, the current map files are used as they are.
        $nodePath = (Get-Command node.exe -ErrorAction SilentlyContinue).Source
        if ($nodePath -and (Test-Path -LiteralPath (Join-Path $projectRoot 'node_modules\mapshaper'))) {
            Write-Host 'Generation de la carte allegee...' -ForegroundColor Cyan
            Push-Location $projectRoot
            try {
                & $nodePath 'scripts/halve-borders.mjs'
                if ($LASTEXITCODE -ne 0) { Write-Warning 'Carte non regeneree : les fichiers actuels sont conserves.' }
            } finally { Pop-Location }
        } else {
            Write-Host 'Node.js ou les dependances du projet sont absents : carte actuelle conservee.'
        }
        # Rebuild both services on each new session; Docker keeps unchanged layers cached.
        # A failed build stops startup rather than opening outdated images.
        Write-Host 'Compilation du jeu et du moteur Rust (cache Docker conserve)...' -ForegroundColor Cyan
        Invoke-Docker ($composeArgs + @('build', 'atlas', 'engine'))
        Write-Host 'Demarrage du jeu mis a jour...'
        Invoke-Docker ($composeArgs + @('up', '-d', '--no-build'))
        $deadline = (Get-Date).AddSeconds(45)
        while ($true) {
            try {
                $health = Invoke-RestMethod "${gameUrl}api/health" -TimeoutSec 2
                if ($health.status -eq 'ok') { break }
            } catch { }
            if ((Get-Date) -ge $deadline) { throw "Le moteur ne repond pas sur le port $gamePort." }
            Start-Sleep -Milliseconds 500
        }
        if ($Browser -and -not $NoBrowser) { Start-Process $gameUrl }
        Write-Host ''
        Write-Host "Jeu pret : ouvrez $gameUrl dans votre navigateur" -ForegroundColor Green
        Write-Host 'Gardez cette fenetre ouverte pendant la partie.'
        Write-Host 'Fermez-la, ou appuyez sur Entree, pour quitter le jeu.'
        if ($Headless) { while (-not $watchdog.HasExited) { Start-Sleep -Seconds 1 } }
        else { Read-Host | Out-Null }
    }
} catch {
    Write-Host "ERREUR : $($_.Exception.Message)" -ForegroundColor Red
    $exitCode = 1
} finally {
    if ($armed) {
        Write-Host 'Sauvegarde et arret du jeu...'
        [System.IO.File]::WriteAllText((Join-Path $SessionDirectory 'stop'), 'stop')
        if (-not $watchdog.WaitForExit(60000)) {
            Write-Host "L'arret prend plus de temps que prevu. Voir $SessionDirectory."
            $exitCode = 1
        } elseif (-not (Test-Path -LiteralPath (Join-Path $SessionDirectory 'stopped'))) {
            Write-Host "L'arret a echoue. Voir $SessionDirectory\watch-error.log." -ForegroundColor Red
            $exitCode = 1
        } else { Write-Host 'Jeu arrete. Sauvegarde conservee.' -ForegroundColor Green }
    }
}
exit $exitCode
