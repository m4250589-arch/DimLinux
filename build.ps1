$ErrorActionPreference='Stop'
$base='debian-live-13.8.0-amd64-kde.iso'
$target='DimLinux-0.1.iso'
if (Test-Path $target) { throw 'Output ISO already exists' }
if (!(Test-Path $base)) {
    foreach ($folder in @('current-live','archive/13.8.0-live')) {
        curl.exe -fL --retry 2 -o ($base+'.part') ('https://cdimage.debian.org/debian-cd/'+$folder+'/amd64/iso-hybrid/'+$base)
        if ($LASTEXITCODE -eq 0) { Move-Item ($base+'.part') $base; break }
    }
}
Write-Host 'Checking Debian ISO...'
if ((Get-FileHash $base -Algorithm SHA256).Hash -ne '6ef2eef1c21766fb9be53c668e4420719e4f0c07c836d9eaad8dcc74ad4dfc91') { throw 'Wrong Debian ISO' }
$src=[IO.File]::OpenRead((Resolve-Path $base).Path)
$patch=[IO.File]::OpenRead((Resolve-Path 'data.bin').Path)
$out=[IO.File]::Create((Join-Path $PWD ($target+'.part')))
try {
    $buf=New-Object byte[] 4194304
    $segments=ConvertFrom-Json (Get-Content ranges.json -Raw)
    foreach ($pair in $segments) {
        $reader=$patch
        if ($pair[0] -ge 0) { $reader=$src; $src.Position=[long]$pair[0] }
        $remaining=[long]$pair[1]
        while ($remaining -gt 0) {
            $n=$reader.Read($buf,0,[int][Math]::Min($remaining,[long]$buf.Length))
            if ($n -le 0) { throw 'Unexpected end of input' }
            $out.Write($buf,0,$n)
            $remaining-=$n
        }
    }
} finally { $out.Dispose(); $src.Dispose(); $patch.Dispose() }
if ((Get-FileHash ($target+'.part') -Algorithm SHA256).Hash -ne 'caccdce8f199f09653181a60fc6f17bdb109ad1fd3187c3b8dd4886f4af59210') { throw 'ISO checksum mismatch' }
Move-Item ($target+'.part') $target
Write-Host 'OK: DimLinux-0.1.iso'
