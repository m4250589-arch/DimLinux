import hashlib,json,os,subprocess,sys
from pathlib import Path
os.chdir(Path(__file__).resolve().parent)
base=Path('debian-live-13.8.0-amd64-kde.iso')
target=Path('DimLinux-0.1.iso')
def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda:f.read(4*1024**2),b''):h.update(chunk)
    return h.hexdigest()
def main():
    if target.exists():sys.exit('DimLinux-0.1.iso already exists')
    if not base.exists():
        for folder in ('current-live','archive/13.8.0-live'):
            url=f'https://cdimage.debian.org/debian-cd/{folder}/amd64/iso-hybrid/{base}'
            if not subprocess.call(['curl','-fL','--retry','2','-o',str(base)+'.part',url]):
                os.replace(str(base)+'.part',base)
                break
    print('Checking Debian ISO...',flush=True)
    if not base.exists() or digest(base)!='6ef2eef1c21766fb9be53c668e4420719e4f0c07c836d9eaad8dcc74ad4dfc91':
        sys.exit('Missing or incorrect Debian ISO. See README.md')
    part=Path(str(target)+'.part')
    with base.open('rb') as src,open('data.bin','rb') as patch,part.open('wb') as out:
        for offset,size in json.loads(Path('ranges.json').read_text()):
            reader=src if offset>=0 else patch
            if offset>=0:src.seek(offset)
            while size:
                buf=reader.read(min(size,4*1024**2))
                if not buf:sys.exit('Unexpected end of input')
                out.write(buf)
                size-=len(buf)
    if digest(part)!=Path('SHA256SUMS').read_text().split()[0]:sys.exit('ISO checksum mismatch')
    part.rename(target)
    print('OK:',target.resolve())
if __name__=='__main__':main()
