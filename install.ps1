# Install goh for PowerShell on Windows in one command:
#
#   irm https://raw.githubusercontent.com/caophuoclong/goh/main/install.ps1 | iex
#
# From a checkout or a downloaded copy, where options are possible:
#
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 [options]
#     -Version 1.2.3    a given release instead of the latest
#     -FromSource       build with cargo instead of downloading (this is also the fallback)
#     -Package FILE     install a package already on disk (goh-VERSION-x86_64-pc-windows-msvc.zip)
#     -Wsl              also install goh in the default WSL distro (-Distro NAME for another one)
#     -NoProfile        do not touch any PowerShell profile
#     -NoPath           do not add the install folder to your user PATH
#     -Uninstall        remove the programs, the PATH entry and the profile blocks
#
# It puts goh.exe, gohd.exe and goh-popup.exe in %LOCALAPPDATA%\Programs\goh ($env:GOH_BIN names another folder),
# checks the SHA-256 of what it downloads, adds that folder to your user PATH, and adds one marked block to the
# profile of Windows PowerShell and, when installed, of PowerShell 7 ($env:GOH_RC names one file instead).
# It never changes the execution policy.
param(
    [string]$Version = $env:GOH_VERSION,
    [string]$Package,
    [string]$Distro,
    [switch]$FromSource,
    [switch]$Wsl,
    [switch]$NoProfile,
    [switch]$NoPath,
    [switch]$Uninstall
)

# A child scope: under `irm | iex` nothing here (preferences, functions) stays behind in your session.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # the progress bar makes downloads in Windows PowerShell very slow

    $slug = if ($env:GOH_SLUG) { $env:GOH_SLUG } else { 'caophuoclong/goh' }
    $releases = if ($env:GOH_RELEASES) { $env:GOH_RELEASES } else { "https://github.com/$slug/releases" }
    $bin = if ($env:GOH_BIN) { $env:GOH_BIN } else { Join-Path $env:LOCALAPPDATA 'Programs\goh' }
    $goh = Join-Path $bin 'goh.exe'
    $programs = 'goh.exe', 'gohd.exe', 'goh-popup.exe'
    $target = 'x86_64-pc-windows-msvc' # also what Windows on ARM runs, emulated
    $wanted = "$Version" -replace '^v', ''

    function Say([string]$Text) { Write-Host "goh: $Text" }

    # The profiles to write to, each with the program that reads it.
    function Get-Profiles {
        if ($env:GOH_RC) { return @{ File = $env:GOH_RC; Shell = 'powershell.exe' } }
        $documents = [Environment]::GetFolderPath('MyDocuments')
        @{ File = Join-Path $documents 'WindowsPowerShell\Microsoft.PowerShell_profile.ps1'; Shell = 'powershell.exe' }
        $seven = Join-Path $documents 'PowerShell\Microsoft.PowerShell_profile.ps1'
        if ((Get-Command pwsh.exe -ErrorAction SilentlyContinue) -or (Test-Path $seven)) {
            @{ File = $seven; Shell = 'pwsh.exe' }
        }
    }

    # The policy a new window of that PowerShell would have. The Process scope is left out: it is how this script
    # may have been started (-ExecutionPolicy Bypass), not what your next window gets.
    function Get-Policy([string]$Shell) {
        if (-not (Get-Command $Shell -ErrorAction SilentlyContinue)) { return 'RemoteSigned' }
        $ask = 'foreach ($s in ''MachinePolicy'', ''UserPolicy'', ''CurrentUser'', ''LocalMachine'') { $p = Get-ExecutionPolicy -Scope $s; if ($p -ne ''Undefined'') { return \"$p\" } }; return ''Restricted'''
        $saved = $env:PSModulePath
        try {
            # PowerShell 7 and 5.1 do not load each other's modules: let the child build its own module path.
            $env:PSModulePath = $null
            $answer = (& $Shell -NoLogo -NoProfile -NonInteractive -Command $ask | Out-String).Trim()
        } finally { $env:PSModulePath = $saved }
        if ($answer) { $answer } else { 'Restricted' }
    }

    function Stop-Goh {
        if (Test-Path $goh) { try { & $goh stop | Out-Null } catch { } }
        # The popups belong to open shells: stop them so their file can be replaced.
        Get-Process goh-popup, gohd -ErrorAction SilentlyContinue |
            Where-Object { $_.Path -and $_.Path.StartsWith($bin, [StringComparison]::OrdinalIgnoreCase) } |
            Stop-Process -Force -ErrorAction SilentlyContinue
    }

    # The user PATH is read and written unexpanded, so entries such as %USERPROFILE%\bin stay as they are.
    function Set-UserPath([bool]$Present) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
        try {
            $old = [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            $entries = @($old -split ';' | Where-Object { $_ })
            $has = $entries -contains $bin
            if ($has -eq $Present) { return }
            if ($Present) { $entries += $bin } else { $entries = @($entries | Where-Object { $_ -ne $bin }) }
            $kind = if ($old) { $key.GetValueKind('Path') } else { [Microsoft.Win32.RegistryValueKind]::ExpandString }
            $key.SetValue('Path', ($entries -join ';'), $kind)
        } finally { $key.Close() }
        # Setting and removing a throwaway variable tells running programs that the environment changed.
        [Environment]::SetEnvironmentVariable('GOH_INSTALLING', '1', 'User')
        [Environment]::SetEnvironmentVariable('GOH_INSTALLING', $null, 'User')
        if ($Present) { Say "added $bin to your PATH" } else { Say "removed $bin from your PATH" }
    }

    # Replace through a rename: a program that is still running can be renamed, not overwritten.
    function Install-Programs([string]$From) {
        foreach ($name in $programs) {
            if (-not (Test-Path (Join-Path $From $name))) { throw "$name is missing in $From" }
        }
        New-Item -ItemType Directory -Force $bin | Out-Null
        Stop-Goh
        foreach ($name in $programs) {
            $to = Join-Path $bin $name
            $old = "$to.old"
            Remove-Item $old -Force -ErrorAction SilentlyContinue
            if (Test-Path $to) { Move-Item $to $old -Force }
            Copy-Item (Join-Path $From $name) $to
            Unblock-File $to
            Remove-Item $old -Force -ErrorAction SilentlyContinue
        }
    }

    function Test-Checksum([string]$File, [string]$Line) {
        $expected = ($Line.Trim() -split '\s+')[0]
        $actual = (Get-FileHash $File -Algorithm SHA256).Hash
        if ($actual -ne $expected) { throw "$(Split-Path -Leaf $File) does not match its SHA-256: nothing was installed" }
    }

    function Expand-Package([string]$File, [string]$Work) {
        $name = [IO.Path]::GetFileNameWithoutExtension($File)
        Expand-Archive $File -DestinationPath $Work -Force
        $inside = Join-Path $Work "$name\bin"
        if (-not (Test-Path $inside)) { throw "$(Split-Path -Leaf $File) is not a goh package (no $name\bin inside)" }
        Install-Programs $inside
        Say "installed $name in $bin"
    }

    function Get-LatestVersion {
        $page = Invoke-WebRequest -UseBasicParsing "$releases/latest"
        $url = if ($page.BaseResponse.ResponseUri) { $page.BaseResponse.ResponseUri } else { $page.BaseResponse.RequestMessage.RequestUri }
        if ("$url" -notmatch '/tag/v(.+)$') { throw "could not find the latest release of $slug" }
        $Matches[1]
    }

    # False when there is nothing to download (then the source is built). A wrong checksum stops everything.
    function Install-Release([string]$Work) {
        try {
            $ver = if ($wanted) { $wanted } else { Get-LatestVersion }
            $file = "goh-$ver-$target.zip"
            Say "downloading $file"
            $zip = Join-Path $Work $file
            Invoke-WebRequest -UseBasicParsing "$releases/download/v$ver/$file" -OutFile $zip
            $sums = Join-Path $Work 'SHA256SUMS'
            Invoke-WebRequest -UseBasicParsing "$releases/download/v$ver/SHA256SUMS" -OutFile $sums
        } catch {
            Say "no release package: $($_.Exception.Message)"
            return $false
        }
        $line = Get-Content $sums | Where-Object { $_.EndsWith(" $file") } | Select-Object -First 1
        if (-not $line) { throw "SHA256SUMS has no line for $file" }
        Test-Checksum $zip $line
        Expand-Package $zip $Work
        $true
    }

    function Install-Source([string]$Work) {
        if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
            throw 'cargo not found: install Rust (https://rustup.rs) and the Visual Studio C++ build tools, then run this again'
        }
        if ($PSScriptRoot -and (Test-Path (Join-Path $PSScriptRoot 'crates\goh-daemon'))) {
            $source = $PSScriptRoot
        } else {
            if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'git not found (needed to fetch the source)' }
            $source = Join-Path $Work 'src'
            $branch = @()
            if ($wanted) { $branch = @('--branch', "v$wanted") }
            Say "fetching https://github.com/$slug"
            & git clone --depth 1 --quiet @branch "https://github.com/$slug.git" $source
            if ($LASTEXITCODE -ne 0) { throw 'could not fetch the source' }
        }
        Say 'building (release); the first build takes a few minutes'
        Push-Location $source
        try {
            & cargo build --release --locked -p goh-daemon -p goh-popup
            if ($LASTEXITCODE -ne 0) { throw 'the build failed (output above)' }
        } finally { Pop-Location }
        $built = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $source 'target' }
        Install-Programs (Join-Path $built 'release')
        Say "built and installed in $bin"
    }

    function Add-Blocks {
        foreach ($p in Get-Profiles) {
            $policy = Get-Policy $p.Shell
            if ($policy -eq 'Restricted' -or $policy -eq 'AllSigned') {
                # A profile that may not run would only print an error in every new window.
                Say "$($p.Shell) has the execution policy $policy, so it would not run your profile: $($p.File) was left alone."
                Say "To use goh there, run in that PowerShell:  Set-ExecutionPolicy -Scope CurrentUser RemoteSigned"
                Say "then:  goh setup --shell pwsh --rc `$PROFILE"
                continue
            }
            & $goh setup --shell pwsh --rc $p.File
            if ($LASTEXITCODE -ne 0) { Say "could not write $($p.File) (message above)" }
        }
    }

    function Install-Wsl {
        if (-not (Get-Command wsl.exe -ErrorAction SilentlyContinue)) { Say 'WSL is not installed: skipped'; return }
        $on = @()
        if ($Distro) { $on = @('-d', $Distro) }
        $arguments = ''
        if ($wanted) { $arguments = " -s -- --version $wanted" }
        Say 'installing goh in WSL'
        # No quotes inside the argument: Windows PowerShell 5.1 drops them when it starts a program.
        & wsl.exe @on -- sh -c "curl -fsSL https://raw.githubusercontent.com/$slug/main/install.sh | sh$arguments"
        if ($LASTEXITCODE -ne 0) { Say 'installing goh in WSL failed (output above)' }
    }

    if ($Uninstall) {
        if (-not $NoProfile) {
            if (Test-Path $goh) {
                foreach ($p in Get-Profiles) {
                    if (Test-Path $p.File) { & $goh setup --shell pwsh --rc $p.File --uninstall }
                }
            } else {
                Say "$goh is not there: delete the lines between '# >>> goh >>>' and '# <<< goh <<<' in your profile yourself"
            }
        }
        Stop-Goh
        foreach ($name in $programs) {
            $file = Join-Path $bin $name
            Remove-Item "$file.old" -Force -ErrorAction SilentlyContinue
            if (Test-Path $file) { Remove-Item $file -Force }
        }
        if ((Test-Path $bin) -and -not (Get-ChildItem $bin -Force)) { Remove-Item $bin }
        if (-not $NoPath) { Set-UserPath $false }
        Say 'uninstalled. Open windows keep the adapter until you close them'
        Say "your specs, settings and learned data stay ($HOME\.config\goh, $HOME\.local); delete them if you want them gone"
        if ($Wsl) { Say 'goh in WSL: run `./install.sh --uninstall` there' }
        return
    }

    if ($env:OS -ne 'Windows_NT') { throw 'install.ps1 is for Windows; on macOS and Linux use install.sh' }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $work = Join-Path ([IO.Path]::GetTempPath()) "goh-install-$PID"
    New-Item -ItemType Directory -Force $work | Out-Null
    try {
        if ($Package) {
            $file = (Resolve-Path $Package).Path
            if (Test-Path "$file.sha256") { Test-Checksum $file (Get-Content "$file.sha256" -Raw) }
            else { Say "no $(Split-Path -Leaf $file).sha256 next to it: its checksum is not checked" }
            Expand-Package $file $work
        } elseif ($FromSource) {
            Install-Source $work
        } elseif (-not (Install-Release $work)) {
            if ($wanted) { throw "could not install goh $wanted from a release package" }
            Say 'falling back to building from source'
            Install-Source $work
        }
    } finally {
        Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    }

    if (-not $NoPath) {
        Set-UserPath $true
        if (($env:PATH -split ';') -notcontains $bin) { $env:PATH = "$bin;$env:PATH" }
    }
    if (-not $NoProfile) { Add-Blocks }
    & $goh restart | Out-Null
    & $goh doctor
    if ($Wsl) { Install-Wsl }
    Say 'done. Open a new Windows Terminal tab, type: git ch  and press Tab'
}
