$ErrorActionPreference='Stop'
$base='DimLinux-0.2.iso'
$target='DimLinux-0.1.iso'
if (Test-Path $target) { throw 'Output ISO already exists' }
Write-Host 'Checking DimLinux 0.2 ISO...'
if ((Get-FileHash $base -Algorithm SHA256).Hash -ne '81122b048a9673cfc273c252e50d4b5e1a1b9857cdd72863751893dbc205eac0') { throw 'Wrong DimLinux 0.2 ISO' }
$src=[IO.File]::OpenRead((Resolve-Path $base).Path)
$patch=[IO.File]::OpenRead((Resolve-Path 'data.bin').Path)
$out=[IO.File]::Create((Join-Path $PWD ($target+'.part')))
try {
    $buf=New-Object byte[] 4194304
    $segments=ConvertFrom-Json (Get-Content ranges.json -Raw)
    foreach ($pair in $segments) {
        $reader=$patch
        if ($pair[0] -ge 0) { $reader=$src; $src.Position=$out.Position }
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
