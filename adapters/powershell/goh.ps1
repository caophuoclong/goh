# goh.ps1 — spec-driven completion for PowerShell (pwsh and Windows PowerShell) through
# Register-ArgumentCompleter -Native for Tab. On PowerShell 7.2+ with PSReadLine 2.2.2+, a predictor also shows goh's
# suggestions in PSReadLine's list as you type (compiled once into ~/.cache/goh/powershell, see Import-GohPredictor).
# Dot-source it from $PROFILE:  . /path/to/goh.ps1
# Fail-open: any error returns no candidates and PowerShell falls back to its own completion.

$script:GohSession = "pwsh-$PID"
# Windows PowerShell 5.1 has no $IsWindows.
$script:GohWindows = $env:OS -eq 'Windows_NT'
# For goh doctor: this shell has the adapter, and this is its startup file.
$env:GOH_ADAPTER = "pwsh:$PID"
$env:GOH_PROFILE = "$PROFILE"

# Run goh and read what it prints as UTF-8, which Windows PowerShell would otherwise not assume.
function Invoke-Goh {
    $encoding = [Console]::OutputEncoding
    try {
        [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
        & goh @args 2>$null
    } finally {
        [Console]::OutputEncoding = $encoding
    }
}

# For goh menu --hex: a quote in an argument does not survive PowerShell's passing it to a program.
function ConvertTo-GohHex([string]$Text) {
    [BitConverter]::ToString([Text.Encoding]::UTF8.GetBytes($Text)).Replace('-', '')
}

$script:GohComplete = {
    param($wordToComplete, $commandAst, $cursorPosition)
    try {
        $text = $commandAst.Extent.Text
        $offset = [Math]::Min([Math]::Max($cursorPosition - $commandAst.Extent.StartOffset, 0), $text.Length)
        $before = $text.Substring(0, $offset)
        if ($wordToComplete -eq '' -and -not $before.EndsWith(' ')) { $before += ' ' }
        $utf8 = [System.Text.Encoding]::UTF8
        $point = $utf8.GetByteCount($before)
        $curBytes = $utf8.GetByteCount($wordToComplete)
        $out = Invoke-Goh menu --session $script:GohSession --cwd (ConvertTo-GohHex (Get-Location).ProviderPath) --limit 50 --cursor-byte $point --buffer (ConvertTo-GohHex $before) --hex
        if ($LASTEXITCODE -ne 0) { return }
        foreach ($line in $out) {
            $f = $line.Split([char]0x1f)
            if ([int]$f[0] -ne ($point - $curBytes) -or [int]$f[1] -ne $point) { continue }
            $insert = $f[5].TrimEnd(' ')
            # On Windows goh escapes as PowerShell does; elsewhere it escapes for a Unix shell.
            if (-not $script:GohWindows) {
                $insert = $insert.Replace('\ ', ' ')
                if ($insert -match '\s') { $insert = "'" + $insert.Replace("'", "''") + "'" }
            }
            $desc = if ($f[6]) { $f[6] } else { $f[4] }
            [System.Management.Automation.CompletionResult]::new($insert, $f[4], 'ParameterValue', $desc)
        }
    } catch { }
}

function Register-GohCompleters {
    $names = Invoke-Goh specs | ForEach-Object { ($_ -split "`t")[0] } | Where-Object { $_ }
    if ($names) { Register-ArgumentCompleter -Native -CommandName $names -ScriptBlock $script:GohComplete }
}

# Where gohd listens, as crates/goh-daemon/src/paths.rs decides it.
function Get-GohSocket {
    if ($env:GOH_SOCKET) { return $env:GOH_SOCKET }
    if ($env:XDG_RUNTIME_DIR) { return (Join-Path $env:XDG_RUNTIME_DIR 'goh/gohd.sock') }
    if ($script:GohWindows) { return (Join-Path $env:USERPROFILE '.local\state\goh\gohd.sock') }
    "/tmp/goh-$(& id -u)/gohd.sock"
}

# Assemblies Add-Type must reference for the predictor (found in the spike; empty when the defaults suffice).
$script:GohPredictorRefs = @()

# The predictor PSReadLine asks on every key. It must answer within 20 ms, so it asks gohd over its socket (about 1 ms)
# rather than starting `goh` (6-9 ms). The source is kept here so `goh init pwsh` carries it too.
$script:GohPredictorSource = @'
using System;
using System.Collections.Generic;
using System.Net.Sockets;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Management.Automation;
using System.Management.Automation.Subsystem;
using System.Management.Automation.Subsystem.Prediction;

namespace Goh
{
    public static class State
    {
        public static volatile string Socket = "";
        // PowerShell's location is not the process's working directory: goh.ps1 keeps this one up to date.
        public static volatile string Cwd = "/";
        // Its own session, apart from the Tab completer's ps-<pid>: gohd answers Stale to a generation older than the
        // session's latest, and `goh menu` counts generations from the clock.
        public static readonly string Session = "ps-" + Environment.ProcessId + "-predict";
    }

    public sealed class Predictor : ICommandPredictor
    {
        internal static readonly Guid Identifier = new Guid("6f3c2d8e-5a1b-4c7e-9d2f-0b8a7e6c5d41");
        private const int MaxFrame = 16 * 1024;
        private const int MaxSuggestions = 10;
        // Seeded from the clock (nanoseconds, as `goh menu` counts) so it is never behind what the daemon has seen.
        private static long _generation = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() * 1000000L;

        public Guid Id => Identifier;
        public string Name => "goh";
        public string Description => "Suggestions from goh's completion specs";

        public SuggestionPackage GetSuggestion(PredictionClient client, PredictionContext context, CancellationToken cancellationToken)
        {
            string line = context.InputAst.Extent.Text;
            if (string.IsNullOrWhiteSpace(line) || line.Contains('\n') || State.Socket.Length == 0) return default;
            try
            {
                var found = Ask(line, Interlocked.Increment(ref _generation));
                return found.Count == 0 ? default : new SuggestionPackage(found);
            }
            catch (Exception)
            {
                return default; // no daemon, too slow, or an answer that does not check out: show nothing
            }
        }

        private static List<PredictiveSuggestion> Ask(string line, long generation)
        {
            byte[] typed = Encoding.UTF8.GetBytes(line);
            byte[] request = JsonSerializer.SerializeToUtf8Bytes(new Dictionary<string, object>
            {
                ["type"] = "complete", ["v"] = 1, ["session_id"] = State.Session, ["generation"] = generation,
                ["shell"] = "pwsh", ["cwd"] = State.Cwd, ["buffer"] = line, ["cursor_byte"] = typed.Length,
                ["editor_state"] = "editing", ["live"] = true,
            });
            using var socket = new Socket(AddressFamily.Unix, SocketType.Stream, ProtocolType.Unspecified);
            socket.SendTimeout = 15;
            socket.ReceiveTimeout = 15;
            socket.Connect(new UnixDomainSocketEndPoint(State.Socket));
            byte[] length = BitConverter.GetBytes(request.Length);
            if (BitConverter.IsLittleEndian) Array.Reverse(length);
            socket.Send(length);
            socket.Send(request);
            byte[] head = Read(socket, 4);
            if (BitConverter.IsLittleEndian) Array.Reverse(head);
            int size = BitConverter.ToInt32(head, 0);
            if (size <= 0 || size > MaxFrame) return new List<PredictiveSuggestion>();
            using var reply = JsonDocument.Parse(Read(socket, size));
            var found = new List<PredictiveSuggestion>();
            var seen = new HashSet<string>();
            if (!reply.RootElement.TryGetProperty("type", out var type) || type.GetString() != "results") return found;
            foreach (var c in reply.RootElement.GetProperty("suggestions").EnumerateArray())
            {
                int start = c.GetProperty("replace_start_byte").GetInt32();
                int end = c.GetProperty("replace_end_byte").GetInt32();
                string insert = c.GetProperty("insert_text").GetString() ?? "";
                if (start < 0 || start > end || end > typed.Length || insert.Length == 0 || HasControl(insert)) continue;
                string whole = Encoding.UTF8.GetString(typed, 0, start) + insert + Encoding.UTF8.GetString(typed, end, typed.Length - end);
                if (whole == line || !seen.Add(whole)) continue;
                string tip = c.TryGetProperty("description", out var d) ? SingleLine(d.GetString()) : null;
                found.Add(new PredictiveSuggestion(whole, tip));
                if (found.Count == MaxSuggestions) break;
            }
            return found;
        }

        // Never trust the wire: like the goh client, drop an insertion with a control character in it (an escape sequence
        // or a newline would act on the terminal or run the line) and blank them out of the tooltip.
        private static bool HasControl(string s)
        {
            foreach (char ch in s) if (char.IsControl(ch)) return true;
            return false;
        }

        private static string SingleLine(string s)
        {
            if (s == null || !HasControl(s)) return s;
            var chars = s.ToCharArray();
            for (int i = 0; i < chars.Length; i++) if (char.IsControl(chars[i])) chars[i] = ' ';
            return new string(chars);
        }

        private static byte[] Read(Socket socket, int count)
        {
            var buffer = new byte[count];
            for (int got = 0; got < count;)
            {
                int n = socket.Receive(buffer, got, count - got, SocketFlags.None);
                if (n == 0) throw new SocketException();
                got += n;
            }
            return buffer;
        }

        public bool CanAcceptFeedback(PredictionClient client, PredictorFeedbackKind feedback) => false;
        public void OnSuggestionDisplayed(PredictionClient client, uint session, int countOrIndex) { }
        public void OnSuggestionAccepted(PredictionClient client, uint session, string acceptedSuggestion) { }
        public void OnCommandLineAccepted(PredictionClient client, IReadOnlyList<string> history) { }
        public void OnCommandLineExecuted(PredictionClient client, string commandLine, bool success) { }
    }

    public sealed class Init : IModuleAssemblyInitializer, IModuleAssemblyCleanup
    {
        public void OnImport() => SubsystemManager.RegisterSubsystem(SubsystemKind.CommandPredictor, new Predictor());
        public void OnRemove(PSModuleInfo module) => SubsystemManager.UnregisterSubsystem(SubsystemKind.CommandPredictor, Predictor.Identifier);
    }
}
'@

# Compile the predictor once per version of its source, then load it. $false (and nothing changed) on PowerShell
# older than 7.2 or on any error. The compiled file is written under a temporary name and moved into place, so a
# half-written dll is never loaded; a cached dll that will not load is deleted and compiled once more.
function Import-GohPredictor {
    if ($PSVersionTable.PSVersion -lt [version]'7.2') { return $false }
    if ('Goh.Predictor' -as [type]) { return $true }
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes($script:GohPredictorSource)
        $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).Substring(0, 16)
        $cacheRoot = if ($env:XDG_CACHE_HOME) { $env:XDG_CACHE_HOME } else { Join-Path $HOME '.cache' }
        $cache = Join-Path $cacheRoot 'goh/powershell'
        $dll = Join-Path $cache "GohPredictor-$hash.dll"
        $loaded = $false
        foreach ($attempt in 1..2) {
            if (-not (Test-Path -LiteralPath $dll)) {
                New-Item -ItemType Directory -Force -Path $cache | Out-Null
                $temp = "$dll.$PID.tmp"
                try {
                    $refs = @{}
                    if ($script:GohPredictorRefs.Count) { $refs.ReferencedAssemblies = $script:GohPredictorRefs }
                    Add-Type -TypeDefinition $script:GohPredictorSource -OutputAssembly $temp -OutputType Library @refs
                    Move-Item -LiteralPath $temp -Destination $dll -Force
                } finally {
                    Remove-Item -LiteralPath $temp -Force -ErrorAction SilentlyContinue
                }
            }
            try {
                Import-Module $dll -ErrorAction Stop
                $loaded = $true
                break
            } catch {
                Remove-Item -LiteralPath $dll -Force -ErrorAction SilentlyContinue
            }
        }
        if (-not $loaded) { return $false }
        [Goh.State]::Socket = Get-GohSocket
        [Goh.State]::Cwd = (Get-Location).ProviderPath
        return $true
    } catch {
        return $false
    }
}

# GOH_LIVE as the shell sees it: the environment variable if you set one, else display.live from the config file
# (`goh config env` prints NAME=value lines, as zsh and bash read them). Empty when neither says. Never throws.
function Get-GohLive {
    try {
        if ($env:GOH_LIVE) { return $env:GOH_LIVE }
        foreach ($line in @(& goh config env 2>$null)) {
            if ([string]$line -match '^GOH_LIVE=(.*)$') { return $Matches[1].Trim() }
        }
    } catch { }
    return ''
}

# Ghost text as you type: add goh to PSReadLine's prediction sources and show the best line after the cursor. Nothing
# at all when GOH_LIVE=off or display.live is false. The user's own choice of source is kept, only widened. Never
# throws.
function Enable-GohPredictor {
    try {
        if ((Get-GohLive) -eq 'off') { return }
        $psrl = Get-Module PSReadLine
        if (-not $psrl -or $psrl.Version -lt [version]'2.2.2') { return }
        if (-not (Import-GohPredictor)) { return }
        # Start the daemon only when its socket is missing: no process per shell start while it is up.
        if (-not (Test-Path -LiteralPath (Get-GohSocket))) { & goh start *> $null }
        $source = (Get-PSReadLineOption).PredictionSource.ToString()
        $wider = switch ($source) { 'None' { 'Plugin' } 'History' { 'HistoryAndPlugin' } default { $source } }
        Set-PSReadLineOption -PredictionSource $wider
        # On Windows the menu is goh's own and the prediction is the ghost text, which → takes (F2 switches to a list).
        $view = if ($script:GohWindows) { 'InlineView' } else { 'ListView' }
        Set-PSReadLineOption -PredictionViewStyle $view
    } catch { }
}

# ---- the menu -------------------------------------------------------------------------------------------------------
# As in zsh, the menu opens and follows what you type, and Tab, the arrows, Enter and Esc work in it. It is drawn by
# goh-popup.exe in a Windows Terminal pane, else as a framed box under the line. Nothing here reads the keyboard by
# itself: each key is a PSReadLine handler that does what it did before while no menu is open.

$global:Goh = @{
    Open = $false; Items = @(); Selected = 0; Top = 0; Moved = $false; History = $false; Pending = $false; Tries = 0
    Line = ''; Cursor = 0; Id = 0; Drawn = 0; Popup = $null; Answer = $null; Overlay = $null; Theme = @{}; Record = $false
    # Case matters: `a` and `A` are two keys.
    Before = New-Object System.Collections.Hashtable
    PopupExe = $null; Display = 'auto'; Rows = 8; Live = $true; LiveMin = 0; EnterRuns = $true; Style = 'box'
}

# The settings: an environment variable you set yourself, else the config file (`goh config env`). Never throws.
function Read-GohSettings {
    $found = @{}
    try {
        foreach ($line in @(Invoke-Goh config env)) {
            if ([string]$line -match '^(GOH_[A-Z_]+)=(.*)$') { $found[$Matches[1]] = $Matches[2].Trim() }
        }
    } catch { }
    foreach ($v in @(Get-ChildItem Env: | Where-Object { $_.Name -like 'GOH_*' })) { $found[$v.Name] = $v.Value }
    $found
}

# ---- asking goh

# The candidates for $Line with the cursor after $Cursor characters, as objects. Offsets are UTF-8 bytes into $Line.
# $Kind: 'all' (Tab), 'live' (as you type) or 'history' (↑ at an empty prompt). Sets $global:Goh.Pending.
function Get-GohItems([string]$Line, [int]$Cursor, [string]$Kind = 'all') {
    $global:Goh.Pending = $false
    $before = [Text.Encoding]::UTF8.GetByteCount($Line.Substring(0, $Cursor))
    $buffer = ConvertTo-GohHex $Line
    # Windows PowerShell drops an empty argument to a program; two quotes arrive as one.
    if (-not $buffer -and $PSVersionTable.PSVersion -lt [version]'7.3') { $buffer = '""' }
    $flags = @('--labels')
    if ($Kind -eq 'live') { $flags += '--live', '--late' }
    if ($Kind -eq 'history') { $flags += '--history' }
    $out = Invoke-Goh menu @flags --session "pwsh-tab-$PID" --cwd (ConvertTo-GohHex (Get-Location).ProviderPath) --limit 50 --cursor-byte $before --buffer $buffer --hex
    foreach ($row in @($out)) {
        if ($row -eq 'pending') { $global:Goh.Pending = $true; continue }
        $f = ([string]$row).Split([char]0x1f)
        if ($f.Count -lt 10) { continue }
        # Never trust the wire: an insertion with a control character in it could run the line.
        if ($f[5] -match '[\x00-\x1f\x7f]') { continue }
        [pscustomobject]@{
            Start = [int]$f[0]; End = [int]$f[1]; Cursor = [int]$f[2]; Kind = $f[3]; Label = $f[4] -replace '[\x00-\x1f\x7f]', ' '
            Insert = $f[5]; Description = $f[6] -replace '[\x00-\x1f\x7f]', ' '; Ranges = $f[7]; TakesValue = [bool]$f[8]
            Depth = 0; Tree = ''
        }
    }
}

# The line with the candidate taken, and where the cursor then is, in characters.
function Get-GohSpliced([string]$Line, $Item) {
    $utf8 = [Text.Encoding]::UTF8
    $bytes = $utf8.GetBytes($Line)
    $start = $utf8.GetString($bytes, 0, $Item.Start).Length
    $end = $utf8.GetString($bytes, 0, [Math]::Min($Item.End, $bytes.Length)).Length
    $into = $utf8.GetString($utf8.GetBytes($Item.Insert), 0, $Item.Cursor - $Item.Start).Length
    @{ Start = $start; Length = $end - $start; Cursor = $start + $into; Line = $Line.Substring(0, $start) + $Item.Insert + $Line.Substring($end) }
}

# Put a candidate on the line, and let goh learn the choice.
function Set-GohChoice($Item) {
    $line = $global:Goh.Line
    $to = Get-GohSpliced $line $Item
    [Microsoft.PowerShell.PSConsoleReadLine]::Replace($to.Start, $to.Length, $Item.Insert)
    [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($to.Cursor)
    if ($Item.Kind -ne 'history') {
        Invoke-Goh learn --cwd (Get-Location).ProviderPath --prefix $line.Substring(0, $to.Start) --label $Item.Label | Out-Null
    }
}

# ---- drawing: the popup

function Start-GohPopup {
    if ($global:Goh.Popup -and -not $global:Goh.Popup.HasExited) { return }
    $start = New-Object Diagnostics.ProcessStartInfo $global:Goh.PopupExe
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardInput = $true
    $start.RedirectStandardOutput = $true
    $global:Goh.Popup = [Diagnostics.Process]::Start($start)
    $global:Goh.Answer = $null
    $global:Goh.Overlay = $null
}

# One line of JSON, as UTF-8 whatever the console's code page is.
function Send-GohPopup([string]$Json) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Json + "`n")
    $global:Goh.Popup.StandardInput.BaseStream.Write($bytes, 0, $bytes.Length)
    $global:Goh.Popup.StandardInput.BaseStream.Flush()
}

# The popup's next answer, waiting at most $Wait ms; $null if there is none yet.
function Read-GohPopup([int]$Wait) {
    if (-not $global:Goh.Answer) { $global:Goh.Answer = $global:Goh.Popup.StandardOutput.ReadLineAsync() }
    if (-not $global:Goh.Answer.Wait($Wait)) { return $null }
    $line = $global:Goh.Answer.Result
    $global:Goh.Answer = $null
    return $line
}

# Does Enter take the highlighted candidate (and not run the line as typed)?
function Test-GohEnterTakes {
    $g = $global:Goh
    if ($g.Moved) { return $true }
    if ($g.Items.Count -ne 1) { return $false }
    # A word that already names a file or folder is run as typed.
    $to = Get-GohSpliced $g.Line $g.Items[0]
    $word = $g.Line.Substring($to.Start, $to.Length)
    if ($word -and (Test-Path -LiteralPath $word -ErrorAction SilentlyContinue)) { return $false }
    return $g.Items[0].Insert.TrimEnd() -ne $word
}

function ConvertTo-GohFrame {
    $g = $global:Goh
    $rows = New-Object System.Collections.Generic.List[object]
    foreach ($i in $g.Items) {
        $ranges = New-Object System.Collections.Generic.List[object]
        foreach ($r in $i.Ranges.Split(',')) {
            if ($r -match '^(\d+)-(\d+)$') { $ranges.Add([int[]]@([int]$Matches[1], [int]$Matches[2])) }
        }
        $kind = if ($i.Kind -eq 'option' -and -not $i.TakesValue) { 'flag' } else { $i.Kind }
        $description = if ($i.Description) { $i.Description } else { $i.Kind }
        $rows.Add(@{ label = $i.Label; description = $description; kind = $kind; tree = $i.Tree; match_ranges = $ranges })
    }
    $context = [string]@($g.Line.Trim() -split '\s+')[0]
    if ($g.Pending) { $context = "$context $([char]0x2026)" }
    ConvertTo-Json -Compress -Depth 6 @{
        type = 'show'; anchor = 'auto'; mode = $g.Display; max_rows = $g.Rows; enter_accepts = [bool](Test-GohEnterTakes)
        theme = $g.Theme
        state = @{ id = "goh-pwsh-$PID-$($g.Id)"; items = $rows; selected = $g.Selected; window_start = $g.Top; context = $context }
    }
}

# $false: the popup does not draw here (its first answer says so).
function Show-GohOverlay {
    $g = $global:Goh
    if (-not $g.PopupExe -or $g.Display -eq 'inline') { return $false }
    try {
        Start-GohPopup
        if ($g.Overlay -eq $false) { return $false }
        while ($null -ne (Read-GohPopup 0)) { }
        Send-GohPopup (ConvertTo-GohFrame)
        if ($null -eq $g.Overlay) {
            $answer = Read-GohPopup 3000
            $g.Overlay = [bool]($answer -and $answer.Contains('"display":"overlay"'))
        }
        return $g.Overlay
    } catch { return $false }
}

# ---- drawing: the box under the line, where the popup cannot draw

function Format-GohCell([string]$Text, [int]$Width) {
    if ($Width -le 0) { return '' }
    if ($Text.Length -gt $Width) { return $Text.Substring(0, $Width - 1) + [char]0x2026 }
    $Text.PadRight($Width)
}

function Clear-GohBox {
    $g = $global:Goh
    if (-not $g.Drawn) { return }
    $left = [Console]::CursorLeft
    $top = [Console]::CursorTop
    $blank = ' ' * ([Console]::WindowWidth - 1)
    for ($row = 1; $row -le $g.Drawn -and $top + $row -lt [Console]::BufferHeight; $row++) {
        [Console]::SetCursorPosition(0, $top + $row)
        [Console]::Write($blank)
    }
    [Console]::SetCursorPosition($left, $top)
    $g.Drawn = 0
}

function Show-GohBox {
    $g = $global:Goh
    Clear-GohBox
    $width = [Math]::Min([Console]::WindowWidth - 1, 72)
    if ($width -lt 20) { return }
    $box = $g.Style -ne 'flat'
    $inner = if ($box) { $width - 2 } else { $width }
    $shown = [Math]::Min($g.Rows, $g.Items.Count)
    $labels = ($g.Items | ForEach-Object { $_.Tree.Length + $_.Label.Length } | Measure-Object -Maximum).Maximum
    $labelWidth = [Math]::Min([int]$labels, [int]($inner / 2))
    $esc = [char]27
    $lines = New-Object System.Collections.Generic.List[string]
    $title = [string]@($g.Line.Trim() -split '\s+')[0]
    if ($box) { $lines.Add([string][char]0x256d + (" $title " + [string]([char]0x2500) * $inner).Substring(0, $inner) + [char]0x256e) }
    for ($n = $g.Top; $n -lt $g.Top + $shown; $n++) {
        $item = $g.Items[$n]
        $text = ' ' + (Format-GohCell ($item.Tree + $item.Label) $labelWidth) + '  '
        $text += Format-GohCell $item.Description ($inner - $text.Length)
        $text = Format-GohCell $text $inner
        if ($n -eq $g.Selected) { $text = "$esc[7m$text$esc[27m" }
        elseif ($item.Description.StartsWith([string][char]0x26a0)) { $text = "$esc[1;31m$text$esc[0m" }
        if ($box) { $text = [string][char]0x2502 + $text + [char]0x2502 }
        $lines.Add($text)
    }
    if ($box) {
        $foot = " $($g.Selected + 1)/$($g.Items.Count)"
        if ($g.Pending) { $foot += ' ' + [char]0x2026 }
        $foot += " $([char]0x00b7) Tab take $([char]0x00b7) Esc close "
        $lines.Add([string][char]0x2570 + ($foot + [string]([char]0x2500) * $inner).Substring(0, $inner) + [char]0x256f)
    }
    $left = [Console]::CursorLeft
    $top = [Console]::CursorTop
    $room = [Console]::BufferHeight - 1 - $top
    if ($room -lt $lines.Count) {
        # Scroll the line up to make room, and tell PSReadLine where it now is.
        $scroll = $lines.Count - $room
        [Console]::SetCursorPosition(0, [Console]::BufferHeight - 1)
        [Console]::Write("`n" * $scroll)
        $top -= $scroll
        [Console]::SetCursorPosition($left, $top)
        [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt($null, $top)
        $left = [Console]::CursorLeft
        $top = [Console]::CursorTop
    }
    # As UTF-8: the console's code page may lack some of these characters.
    $encoding = [Console]::OutputEncoding
    try {
        [Console]::OutputEncoding = New-Object Text.UTF8Encoding $false
        for ($row = 0; $row -lt $lines.Count; $row++) {
            [Console]::SetCursorPosition(0, $top + 1 + $row)
            [Console]::Write($lines[$row])
        }
    } finally { [Console]::OutputEncoding = $encoding }
    [Console]::SetCursorPosition($left, $top)
    $g.Drawn = $lines.Count
}

# ---- the open menu

function Show-GohMenu {
    $g = $global:Goh
    if ($g.Selected -lt $g.Top) { $g.Top = $g.Selected }
    if ($g.Selected -ge $g.Top + $g.Rows) { $g.Top = $g.Selected - $g.Rows + 1 }
    if (Show-GohOverlay) { Clear-GohBox } else { Show-GohBox }
}

function Close-GohMenu {
    $g = $global:Goh
    if ($g.Open -and $g.Popup -and -not $g.Popup.HasExited) { try { Send-GohPopup '{"type":"hide"}' } catch { } }
    try { Clear-GohBox } catch { }
    $g.Open = $false
    $g.History = $false
    $g.Pending = $false
    $g.Items = @()
}

function Open-GohMenu($Items, [string]$Line, [int]$Cursor) {
    $g = $global:Goh
    # An open menu keeps its id, or the popup would blink on every key.
    if (-not $g.Open) { $g.Id++; $g.Overlay = $null }
    $g.Items = @($Items)
    $g.Line = $Line
    $g.Cursor = $Cursor
    $g.Selected = 0
    $g.Top = 0
    $g.Moved = $false
    $g.History = $false
    $g.Open = $true
    Show-GohMenu
}

function Get-GohBuffer {
    $line = $null
    $cursor = 0
    [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line, [ref]$cursor)
    @{ Line = $line; Cursor = $cursor }
}

# Is the open menu still about the line on screen? Another key may have changed it.
function Test-GohMenu {
    if (-not $global:Goh.Open) { return $false }
    $now = Get-GohBuffer
    if ($now.Line -ceq $global:Goh.Line -and $now.Cursor -eq $global:Goh.Cursor) { return $true }
    Close-GohMenu
    return $false
}

# After an edit: open or update the menu for the line, or close it.
function Update-GohLive {
    $g = $global:Goh
    $now = Get-GohBuffer
    if (-not $now.Line.Trim() -or $now.Line.Contains("`n")) { Close-GohMenu; return }
    $items = @(Get-GohItems $now.Line $now.Cursor 'live')
    if ($items.Count) {
        $utf8 = [Text.Encoding]::UTF8
        $typed = $utf8.GetByteCount($now.Line.Substring(0, $now.Cursor)) - $items[0].Start
        if ($typed -lt $g.LiveMin) { $items = @() }
        # A finished word does not open a menu, though an open one stays.
        elseif ($items.Count -eq 1 -and -not $g.Open) {
            $to = Get-GohSpliced $now.Line $items[0]
            if ($items[0].Insert.TrimEnd() -eq $now.Line.Substring($to.Start, $to.Length)) { $items = @() }
        }
    }
    $pending = $g.Pending
    if (-not $items.Count) {
        Close-GohMenu
        # Nothing yet from a slow program: ask again when idle.
        $g.Pending = $pending
        $g.Line = $now.Line
        $g.Cursor = $now.Cursor
        return
    }
    Open-GohMenu $items $now.Line $now.Cursor
}

# While you are not typing: show values that arrived late, and drop a menu another key has left behind.
function global:Update-GohIdle {
    try {
        $g = $global:Goh
        if (-not $g.Open -and -not $g.Pending) { return }
        $now = Get-GohBuffer
        if ($now.Line -cne $g.Line -or $now.Cursor -ne $g.Cursor) { $g.Pending = $false; Close-GohMenu; return }
        if ($g.Pending -and -not $g.Moved) {
            # About 5 s of asking for one line, as in zsh.
            if (++$g.Tries -gt 16) { $g.Pending = $false; if ($g.Open) { Show-GohMenu }; return }
            Update-GohLive
        }
    } catch { }
}

# ---- folders as a tree

function Set-GohTree {
    $items = $global:Goh.Items
    for ($i = 0; $i -lt $items.Count; $i++) {
        $depth = $items[$i].Depth
        $prefix = ''
        for ($level = 1; $level -le $depth; $level++) {
            $more = $false
            for ($j = $i + 1; $j -lt $items.Count -and $items[$j].Depth -ge $level; $j++) {
                if ($items[$j].Depth -eq $level) { $more = $true; break }
            }
            $prefix += if ($level -eq $depth) { if ($more) { "$([char]0x251c)$([char]0x2500) " } else { "$([char]0x2514)$([char]0x2500) " } } elseif ($more) { "$([char]0x2502)  " } else { '   ' }
        }
        $items[$i].Tree = $prefix
    }
}

function Test-GohOpenFolder([int]$At) {
    $items = $global:Goh.Items
    $At + 1 -lt $items.Count -and $items[$At + 1].Depth -gt $items[$At].Depth
}

# → on a folder: what is in it goes under it, and the highlight moves onto the first entry. The line does not change.
function Expand-GohFolder {
    $g = $global:Goh
    $at = $g.Selected
    $folder = $g.Items[$at]
    if (-not (Test-GohOpenFolder $at)) {
        $to = Get-GohSpliced $g.Line $folder
        $found = @(Get-GohItems $to.Line $to.Cursor 'all')
        # Only the folder's own entries (`cd` also offers folders you visit often, wherever they are).
        $inside = @($found | Where-Object {
            $_.Kind -ne 'history' -and $_.Start -eq $folder.Start -and $_.Insert.Length -gt $folder.Insert.Length -and
            $_.Insert.StartsWith($folder.Insert, [StringComparison]::Ordinal)
        })
        if (-not $inside.Count) { return }
        foreach ($entry in $inside) { $entry.End = $folder.End; $entry.Depth = $folder.Depth + 1 }
        $all = New-Object System.Collections.Generic.List[object]
        $all.AddRange([object[]]@($g.Items[0..$at]))
        $all.AddRange([object[]]$inside)
        if ($at + 1 -lt $g.Items.Count) { $all.AddRange([object[]]@($g.Items[($at + 1)..($g.Items.Count - 1)])) }
        $g.Items = $all.ToArray()
        Set-GohTree
    }
    $g.Moved = $true
    $g.Selected = $at + 1
    Show-GohMenu
}

# ← in the tree: closes the folder you are in and goes back onto it. $false on a top-level row.
function Close-GohFolder {
    $g = $global:Goh
    $at = $g.Selected
    if ($g.Items[$at].Depth -gt 0) {
        $parent = $at - 1
        while ($parent -gt 0 -and $g.Items[$parent].Depth -ge $g.Items[$at].Depth) { $parent-- }
    } elseif (Test-GohOpenFolder $at) { $parent = $at }
    else { return $false }
    $last = $parent
    while ($last + 1 -lt $g.Items.Count -and $g.Items[$last + 1].Depth -gt $g.Items[$parent].Depth) { $last++ }
    $all = @($g.Items[0..$parent])
    if ($last + 1 -lt $g.Items.Count) { $all += @($g.Items[($last + 1)..($g.Items.Count - 1)]) }
    $g.Items = $all
    $g.Moved = $true
    $g.Selected = $parent
    Set-GohTree
    Show-GohMenu
    return $true
}

# ---- keys

# What the key did before goh bound it.
function Invoke-GohBefore([string]$Name, $Key, $Arg) {
    $function = $global:Goh.Before[$Name]
    if (-not $function) { $function = 'SelfInsert' }
    [Microsoft.PowerShell.PSConsoleReadLine]::$function($Key, $Arg)
}

function Move-GohSelection([int]$Step) {
    $g = $global:Goh
    $g.Pending = $false
    $g.Selected = ($g.Selected + $Step + $g.Items.Count) % $g.Items.Count
    $g.Moved = $true
    Show-GohMenu
}

function Complete-GohSelection {
    $item = $global:Goh.Items[$global:Goh.Selected]
    Close-GohMenu
    Set-GohChoice $item
    if ($global:Goh.Live -and $item.Kind -ne 'history') { Update-GohLive }
}

function Invoke-GohKey([string]$Name, $Key, $Arg) {
    $handled = $false
    try {
        $g = $global:Goh
        $open = Test-GohMenu
        switch ($Name) {
            'Edit' {
                Invoke-GohBefore $Key.KeyChar.ToString() $Key $Arg
                $handled = $true
                $g.Tries = 0
                # A paste arrives as many keys at once: ask once, after the last.
                if (($g.Live -or $g.Open) -and -not [Console]::KeyAvailable) { Update-GohLive }
            }
            'Backspace' {
                Invoke-GohBefore 'Backspace' $Key $Arg
                $handled = $true
                $g.Tries = 0
                if (($g.Live -or $g.Open) -and -not [Console]::KeyAvailable) { Update-GohLive }
            }
            'Tab' {
                if ($open) { Complete-GohSelection; $handled = $true; break }
                $now = Get-GohBuffer
                if (-not $now.Line.Trim()) { break }
                $items = @(Get-GohItems $now.Line $now.Cursor 'all')
                if ($items.Count -eq 0) { break }
                $handled = $true
                Open-GohMenu $items $now.Line $now.Cursor
                if ($items.Count -eq 1) { Complete-GohSelection }
            }
            'Shift+Tab' { if ($open) { Move-GohSelection -1; $handled = $true } }
            'UpArrow' {
                if ($open) {
                    # In the history menu ↑ goes further back, which is further down the list.
                    if ($g.History) { Move-GohSelection 1 } else { Move-GohSelection -1 }
                    $handled = $true
                    break
                }
                $now = Get-GohBuffer
                if ($now.Line -or -not $g.Record) { break }
                $items = @(Get-GohItems '' 0 'history')
                if (-not $items.Count) { break }
                $handled = $true
                Open-GohMenu $items '' 0
                $g.History = $true
                $g.Moved = $true
                Show-GohMenu
            }
            'DownArrow' {
                if ($open) { if ($g.History) { Move-GohSelection -1 } else { Move-GohSelection 1 }; $handled = $true }
            }
            'RightArrow' {
                if (-not $open) { break }
                $handled = $true
                if ($g.Items[$g.Selected].Kind -in 'folder', 'directory') { Expand-GohFolder } else { Complete-GohSelection }
            }
            'LeftArrow' {
                if (-not $open) { break }
                if (Close-GohFolder) { $handled = $true } else { Close-GohMenu }
            }
            'Escape' { if ($open) { Close-GohMenu; $g.Pending = $false; $handled = $true } }
            # Take the menu off the screen first; the key then ends the line as before.
            'Ctrl+c' { $g.Pending = $false; if ($open) { Close-GohMenu } }
            'Enter' {
                if (-not $open) { $g.Pending = $false; break }
                $handled = $true
                if (-not (Test-GohEnterTakes)) { Close-GohMenu; Invoke-GohBefore 'Enter' $Key $Arg; break }
                $item = $g.Items[$g.Selected]
                Close-GohMenu
                Set-GohChoice $item
                $folder = $item.Kind -in 'folder', 'directory'
                if ($g.EnterRuns -and -not $item.TakesValue -and -not $folder) { Invoke-GohBefore 'Enter' $Key $Arg }
            }
        }
    } catch {
        try { Close-GohMenu } catch { }
    }
    if (-not $handled) {
        try { Invoke-GohBefore $Name $Key $Arg } catch { }
    }
}

# Bind one key, remembering what it did. A key you bound to a script of your own is left to you.
function Register-GohKey([string]$Chord, [string]$Name, [string]$Default) {
    $now = Get-PSReadLineKeyHandler -Bound | Where-Object { $_.Key -ceq $Chord } | Select-Object -First 1
    $function = if ($now) { [string]$now.Function } else { $Default }
    # Loading the adapter again keeps what was there before goh's.
    if ($function -like 'Goh*') { return }
    if (-not [Microsoft.PowerShell.PSConsoleReadLine].GetMethod($function)) { return }
    $store = if ($Name -eq 'Edit') { $Chord } else { $Name }
    if ($Chord -ceq 'Spacebar') { $store = ' ' }
    $global:Goh.Before[$store] = $function
    $handler = [ScriptBlock]::Create("param(`$key, `$arg) Invoke-GohKey '$Name' `$key `$arg")
    Set-PSReadLineKeyHandler -Chord $Chord -BriefDescription "Goh$Name" -ScriptBlock $handler
}

# Take over the keys. GOH_DISPLAY=inline keeps the popup out; $env:GOH_POPUP names another popup.
function Enable-GohMenu {
    try {
        if (-not $script:GohWindows -or -not (Get-Module PSReadLine) -or [Console]::IsOutputRedirected) { return }
        $set = Read-GohSettings
        $g = $global:Goh
        $g.Display = if ($set.GOH_DISPLAY -in 'inline', 'overlay') { $set.GOH_DISPLAY } else { 'auto' }
        $g.PopupExe = $null
        if ($script:GohWindows -and $env:WT_SESSION) {
            $name = if ($env:GOH_POPUP) { $env:GOH_POPUP } else { 'goh-popup.exe' }
            $popup = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($popup) { $g.PopupExe = $popup.Source }
        }
        $number = 0
        if ([int]::TryParse([string]$set.GOH_LIMIT, [ref]$number) -and $number -gt 0) { $g.Rows = $number }
        if ([int]::TryParse([string]$set.GOH_LIVE_MIN, [ref]$number)) { $g.LiveMin = $number }
        $g.Live = $set.GOH_LIVE -ne 'off'
        $g.EnterRuns = $set.GOH_ENTER_RUNS -ne 'off'
        $g.Record = $set.GOH_RECORD -eq 'on'
        if ($set.GOH_INLINE_STYLE) { $g.Style = $set.GOH_INLINE_STYLE }
        Update-GohTheme

        # Characters that may belong to a command line. Other letters (an input method's) still type as before.
        foreach ($code in 33..126) {
            $chord = [string][char]$code
            try { Register-GohKey $chord 'Edit' 'SelfInsert' } catch { }
        }
        Register-GohKey 'Spacebar' 'Edit' 'SelfInsert'
        Register-GohKey 'Backspace' 'Backspace' 'BackwardDeleteChar'
        Register-GohKey 'Tab' 'Tab' 'TabCompleteNext'
        Register-GohKey 'Shift+Tab' 'Shift+Tab' 'TabCompletePrevious'
        Register-GohKey 'UpArrow' 'UpArrow' 'PreviousHistory'
        Register-GohKey 'DownArrow' 'DownArrow' 'NextHistory'
        Register-GohKey 'RightArrow' 'RightArrow' 'ForwardChar'
        Register-GohKey 'LeftArrow' 'LeftArrow' 'BackwardChar'
        Register-GohKey 'Escape' 'Escape' 'RevertLine'
        Register-GohKey 'Enter' 'Enter' 'AcceptLine'
        Register-GohKey 'Ctrl+c' 'Ctrl+c' 'CopyOrCancelLine'

        Get-EventSubscriber -SourceIdentifier PowerShell.OnIdle -ErrorAction SilentlyContinue |
            Where-Object { $_.Action.Command -match 'Update-GohIdle' } | Unregister-Event -ErrorAction SilentlyContinue
        $null = Register-EngineEvent -SourceIdentifier PowerShell.OnIdle -Action { Update-GohIdle }
    } catch { }
}

# The terminal's own colours for the popup, asked between prompts (never while you type).
function Update-GohTheme {
    $global:Goh.Theme = @{}
    foreach ($line in @(Invoke-Goh theme --probe)) {
        if ([string]$line -match '^(surface-base|surface-selected|border-subtle|text-primary|text-muted|accent|text-match) (#[0-9a-f]{6})$') {
            $global:Goh.Theme[$Matches[1]] = $Matches[2]
        }
    }
}
Set-Alias -Name goh-theme-refresh -Value Update-GohTheme -Scope Global

# ---- what the shell knows, and what you ran -------------------------------------------------------------------------

$global:GohShell = @{ Signature = ''; Sequence = 0; History = 0; Prompt = $null; Location = ''; Told = $false; Record = $false }

# Aliases, functions, PATH, the names of exported variables and PSReadLine's history file, so `g checkout ` completes
# as `git checkout `. Sent only when one of them changed.
function Send-GohContext {
    # Only aliases for programs: PowerShell's own point `ls`, `cd`, `kill` at cmdlets, which would hide those specs.
    $aliases = @(Get-Alias | Where-Object { $_.Definition -match '^[\w.\-]+$' -and $_.Definition -notmatch '^[A-Za-z]+-[A-Za-z]+$' } | ForEach-Object { "A`t$($_.Name)`t$($_.Definition)" })
    $functions = @(Get-ChildItem Function: | Where-Object { $_.Name -match '^[A-Za-z][\w\-]*$' -and -not $_.Source } | ForEach-Object { "F`t$($_.Name)" })
    $names = @(Get-ChildItem Env: | ForEach-Object { "E`t$($_.Name)" })
    $history = try { (Get-PSReadLineOption).HistorySavePath } catch { '' }
    $lines = @("P`t$env:PATH") + $(if ($history) { "H`t$history" }) + $aliases + $functions + $names
    $signature = $lines -join "`n"
    if ($signature -ceq $global:GohShell.Signature) { return }
    $global:GohShell.Signature = $signature
    $global:GohShell.Sequence++
    $encoding = $global:OutputEncoding
    try {
        $global:OutputEncoding = New-Object Text.UTF8Encoding $false
        $lines | & goh context --session "pwsh-tab-$PID" --seq $global:GohShell.Sequence *> $null
    } finally { $global:OutputEncoding = $encoding }
}

# Before each prompt: note the folder for `cd`, record a command that succeeded (privacy.recordCommands), refresh the
# shell's context, and once say that a newer release is out.
function Invoke-GohPrompt([bool]$Succeeded) {
    $state = $global:GohShell
    Close-GohMenu
    $global:Goh.Pending = $false
    $folder = (Get-Location).ProviderPath
    if ($folder -cne $state.Location) {
        $state.Location = $folder
        & goh visit $folder *> $null
        if ('Goh.State' -as [type]) { [Goh.State]::Cwd = $folder }
    }
    $last = Get-History -Count 1
    if ($last -and $last.Id -ne $state.History) {
        $state.History = $last.Id
        $line = $last.CommandLine
        # A line starting with a space is never written; quotes do not survive being passed to a program in 5.1.
        if ($state.Record -and $Succeeded -and $line -and -not $line.StartsWith(' ') -and -not $line.Contains("`n")) {
            if ($PSVersionTable.PSVersion -lt [version]'7.3') { $line = $line -replace '(\\*)"', '$1$1\"' }
            & goh record --cwd $folder -- $line *> $null
        }
    }
    Send-GohContext
    if (-not $state.Told) {
        $state.Told = $true
        if ($state.UpdateCheck) { & goh update --notice 2>$null | Out-Host }
    }
}

function Enable-GohPrompt {
    try {
        $set = Read-GohSettings
        $global:GohShell.Record = $set.GOH_RECORD -eq 'on'
        $global:GohShell.UpdateCheck = $set.GOH_UPDATE_CHECK -eq 'on'
        $last = Get-History -Count 1
        if ($last) { $global:GohShell.History = $last.Id }
        if ($global:GohShell.Prompt) { return }
        $global:GohShell.Prompt = $function:prompt
        $function:global:prompt = {
            $succeeded = $?
            $code = $global:LASTEXITCODE
            try { Invoke-GohPrompt $succeeded } catch { }
            $global:LASTEXITCODE = $code
            # Your own prompt may show whether the last command failed: give it the same `$?`.
            if (-not $succeeded) { Write-Error 'goh' -ErrorAction Ignore }
            & $global:GohShell.Prompt
        }
    } catch { }
}

# Give every key and the prompt back.
function global:goh-unload {
    Close-GohMenu
    foreach ($store in @($global:Goh.Before.Keys)) {
        $chord = if ($store -eq ' ') { 'Spacebar' } else { $store }
        Set-PSReadLineKeyHandler -Chord $chord -Function $global:Goh.Before[$store]
    }
    $global:Goh.Before.Clear()
    if ($global:Goh.Popup -and -not $global:Goh.Popup.HasExited) { try { $global:Goh.Popup.Kill() } catch { } }
    if ($global:GohShell.Prompt) { $function:global:prompt = $global:GohShell.Prompt; $global:GohShell.Prompt = $null }
    Get-EventSubscriber -SourceIdentifier PowerShell.OnIdle -ErrorAction SilentlyContinue |
        Where-Object { $_.Action.Command -match 'Update-GohIdle' } | Unregister-Event -ErrorAction SilentlyContinue
}

# What is wrong when nothing shows? Prints each layer's state: run it at a prompt.
function global:goh-status {
    $g = $global:Goh
    $tab = (Get-PSReadLineKeyHandler -Bound | Where-Object { $_.Key -eq 'Tab' } | Select-Object -First 1).Function
    "adapter    Tab is bound to: $tab   display mode: $($g.Display)   as-you-type: $(if ($g.Live) { 'on' } else { 'off' })"
    "goh        $((Get-Command goh -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1).Source)"
    "popup      $(if ($g.PopupExe) { $g.PopupExe } else { 'not used here (needs Windows Terminal and goh-popup.exe): the box is drawn' })"
    "last menu  $(if ($null -eq $g.Overlay) { 'none yet' } elseif ($g.Overlay) { 'popup' } else { 'box' })"
    if ($g.PopupExe) { "gate       $(& $g.PopupExe --resolve 2>&1)" }
    & goh status
}

# Windows has the prompt hook, which Windows PowerShell 5.1 needs; elsewhere the folder change is enough.
if ($script:GohWindows) { Enable-GohPrompt }
else {
    try {
        $ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = {
            & goh visit (Get-Location).ProviderPath *> $null
            if ('Goh.State' -as [type]) { [Goh.State]::Cwd = (Get-Location).ProviderPath }
        }
    } catch { }
}
Register-GohCompleters
Enable-GohPredictor
Enable-GohMenu
