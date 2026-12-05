param([int]$ParentPid = 0, [switch]$Test, [string]$CmdFile = "")

# Windows 10/11 SMTC Bridge for Weyv Studio
# Exits when the parent Electron PID exits so it never locks folders.
# NOTE: no stdin is used. [Console]::In.ReadLineAsync() BLOCKS in Windows PowerShell (.NET Framework),
# which froze the old bridge before it printed anything. Commands arrive via -CmdFile instead.
# Prints one JSON object per line. {"stage":...} lines are progress markers for diagnostics.

function Emit-Stage($msg) {
    Write-Output (@{ stage = $msg } | ConvertTo-Json -Compress)
}
function Emit-Error($msg) {
    try { [Console]::Error.WriteLine($msg) } catch {}
    Write-Output (@{ active = $false; error = $msg } | ConvertTo-Json -Compress)
}

try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch {}
try { $OutputEncoding = New-Object System.Text.UTF8Encoding($false) } catch {}

$apt = ""
try { $apt = [System.Threading.Thread]::CurrentThread.GetApartmentState().ToString() } catch {}
Emit-Stage ("started ps=" + $PSVersionTable.PSVersion + " lang=" + $ExecutionContext.SessionState.LanguageMode + " apt=" + $apt)

try {
    Add-Type -AssemblyName System.Runtime.WindowsRuntime
} catch {
    Emit-Error ("Add-Type WindowsRuntime failed: " + $_.Exception.Message)
    exit 1
}

$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.IsGenericMethod -and $_.GetParameters().Count -eq 1 -and
    $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]

if (-not $asTaskGeneric) {
    Emit-Error ("Could not find WinRT AsTask helper (PowerShell " + $PSVersionTable.PSVersion + ")")
    exit 1
}

# Awaits a WinRT async op with a timeout so a stuck call can never hang the bridge silently
function Await-WinRT($WinRtTask, $ResultType, [int]$TimeoutMs = 10000) {
    $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
    $netTask = $asTask.Invoke($null, @($WinRtTask))
    if (-not $netTask.Wait($TimeoutMs)) { throw "WinRT call timed out after $TimeoutMs ms" }
    return $netTask.Result
}

try {
    [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime] | Out-Null
    [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties, Windows.Media.Control, ContentType = WindowsRuntime] | Out-Null
    [Windows.Storage.Streams.IRandomAccessStreamWithContentType, Windows.Storage.Streams, ContentType = WindowsRuntime] | Out-Null
    [Windows.Storage.Streams.DataReader, Windows.Storage.Streams, ContentType = WindowsRuntime] | Out-Null
} catch {
    Emit-Error ("WinRT media types unavailable (needs Windows 10 1809+): " + $_.Exception.Message)
    exit 1
}
Emit-Stage "types-ok"

try {
    $manager = Await-WinRT ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]) 10000
    if (-not $manager) { throw "SessionManager was null" }
} catch {
    Emit-Error ("SMTC init failed: " + $_.Exception.Message)
    exit 1
}
Emit-Stage "manager-ok"

$lastThumbKey = ""
$lastThumbB64 = ""
$thumbTries = 0
$coverDirty = $false
$needThumb = $false

while ($true) {
    # Watchdog: exit cleanly if parent Electron process has exited
    if ($ParentPid -gt 0 -and -not (Get-Process -Id $ParentPid -ErrorAction SilentlyContinue)) {
        break
    }

    try {
        $sessions = $manager.GetSessions()
        $session = $null
        $sessInfo = ""
        if ($sessions -and $sessions.Count -gt 0) {
            $sessInfo = (@($sessions | ForEach-Object { ([string]$_.SourceAppUserModelId) + ":" + $_.GetPlaybackInfo().PlaybackStatus.ToString() }) -join " | ")
        }

        if ($sessions -and $sessions.Count -gt 0) {
            $playingSpotify = $null; $playingAny = $null; $anySpotify = $null
            foreach ($s in $sessions) {
                $isSp = ($s.SourceAppUserModelId -match 'Spotify')
                $isPl = ($s.GetPlaybackInfo().PlaybackStatus.ToString() -eq 'Playing')
                if ($isSp -and $isPl -and -not $playingSpotify) { $playingSpotify = $s }
                if ($isPl -and -not $playingAny) { $playingAny = $s }
                if ($isSp -and -not $anySpotify) { $anySpotify = $s }
            }
            if ($playingSpotify) { $session = $playingSpotify }
            elseif ($playingAny) { $session = $playingAny }
            elseif ($anySpotify) { $session = $anySpotify }
        }
        if (-not $session) {
            $session = $manager.GetCurrentSession()
        }

        # Playback commands arrive as a one-line file written by Electron (play/pause/next/prev)
        if ($CmdFile -and (Test-Path -LiteralPath $CmdFile)) {
            $cmd = $null
            try {
                $cmd = Get-Content -LiteralPath $CmdFile -Raw -ErrorAction Stop
                Remove-Item -LiteralPath $CmdFile -Force -ErrorAction SilentlyContinue
            } catch {}
            if ($session -and $cmd) {
                switch ($cmd.Trim().ToLower()) {
                    "playpause" { $session.TryTogglePlayPauseAsync() | Out-Null }
                    "next"      { $session.TrySkipNextAsync() | Out-Null }
                    "prev"      { $session.TrySkipPreviousAsync() | Out-Null }
                }
            }
        }

        if ($session) {
            $props = Await-WinRT ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
            $playback = $session.GetPlaybackInfo()
            $timeline = $session.GetTimelineProperties()

            $title = if ($props -and $props.Title) { [string]$props.Title } else { "" }
            $artist = if ($props -and $props.Artist) { [string]$props.Artist } else { "" }
            $album = if ($props -and $props.AlbumTitle) { [string]$props.AlbumTitle } else { "" }
            $appId = if ($session.SourceAppUserModelId) { [string]$session.SourceAppUserModelId } else { "" }
            $isPlaying = ($playback -and $playback.PlaybackStatus.ToString() -eq "Playing")
            $durSec = if ($timeline) { [math]::Round($timeline.EndTime.TotalSeconds, 2) } else { 0 }
            $posSec = if ($timeline) { $timeline.Position.TotalSeconds } else { 0 }
            if ($timeline -and $isPlaying) {
                # Position is only valid as of LastUpdatedTime; add the time elapsed since then
                try {
                    $age = ([DateTimeOffset]::UtcNow - $timeline.LastUpdatedTime).TotalSeconds
                    if ($age -gt 0 -and $age -lt 600) { $posSec += $age }
                } catch {}
            }
            if ($durSec -gt 0 -and $posSec -gt $durSec) { $posSec = $durSec }
            if ($posSec -lt 0) { $posSec = 0 }
            $posSec = [math]::Round($posSec, 2)

            $thumbKey = "$artist|$title"
            if ($thumbKey -ne $lastThumbKey) {
                # New track: reset cover state and the retry budget
                $lastThumbKey = $thumbKey
                $lastThumbB64 = ""
                $thumbTries = 0
                $coverDirty = $false
                $needThumb = $true
            }
            if ($needThumb) {
                $thumbTries++
                if ($props -and $props.Thumbnail) {
                    $thumbBytes = $null
                    $thumbMime = "image/jpeg"
                    try {
                        $stream = Await-WinRT ($props.Thumbnail.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
                        if ($stream.ContentType) { $thumbMime = [string]$stream.ContentType }
                        # Method 1: plain .NET stream copy (most reliable)
                        try {
                            $netStream = [System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($stream)
                            $ms = New-Object System.IO.MemoryStream
                            $netStream.CopyTo($ms)
                            $thumbBytes = $ms.ToArray()
                        } catch {
                            # Method 2: DataReader
                            $size = [uint32]$stream.Size
                            if ($size -gt 0) {
                                $reader = New-Object Windows.Storage.Streams.DataReader($stream.GetInputStreamAt(0))
                                $loadOp = $reader.LoadAsync($size)
                                while ($loadOp.Status.ToString() -eq 'Started') { Start-Sleep -Milliseconds 15 }
                                $thumbBytes = New-Object byte[] $size
                                $reader.ReadBytes($thumbBytes)
                            }
                        }
                        if ($thumbBytes -and $thumbBytes.Length -gt 0 -and $thumbBytes.Length -lt 2500000) {
                            $lastThumbB64 = "data:$thumbMime;base64," + [Convert]::ToBase64String($thumbBytes)
                            $coverDirty = $true
                        }
                    } catch {
                        if ($thumbTries -eq 1 -or $thumbTries -ge 40) { Emit-Stage ("thumbnail failed: " + $_.Exception.Message) }
                    }
                } elseif ($thumbTries -eq 1) {
                    Emit-Stage "no thumbnail offered by this media session (yet)"
                }
                # Chrome/Spotify may publish artwork several seconds after the title: keep trying for ~16 s
                if ($lastThumbB64 -or $thumbTries -ge 40) { $needThumb = $false }
            }

            if ($title) {
                $payload = @{
                    active    = $true
                    source    = "smtc"
                    app       = $appId
                    isSpotify = ($appId -match 'Spotify')
                    title     = $title
                    artist    = $artist
                    album     = $album
                    isPlaying = $isPlaying
                    position  = $posSec
                    duration  = $durSec
                    cover     = $(if ($coverDirty -and -not $Test) { $lastThumbB64 } else { "" })
                    sessions  = $sessInfo
                } | ConvertTo-Json -Compress
                $coverDirty = $false
                Write-Output $payload
            } else {
                Write-Output (@{ active = $false; sessions = $sessInfo; note = "session has no title" } | ConvertTo-Json -Compress)
            }
        } else {
            Write-Output (@{ active = $false; sessions = $sessInfo; note = "no media session" } | ConvertTo-Json -Compress)
        }
    } catch {
        Write-Output (@{ active = $false; error = ("loop: " + $_.Exception.Message) } | ConvertTo-Json -Compress)
    }

    Start-Sleep -Milliseconds 400
}
