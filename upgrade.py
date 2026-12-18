import hashlib,json,os,subprocess,sys
from pathlib import Path
os.chdir(Path(__file__).resolve().parent)
base=Path('DimLinux-0.2.iso')
target=Path('DimLinux-0.1.iso')
def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda:f.read(4*1024**2),b''):h.update(chunk)
    return h.hexdigest()
def main():
    if target.exists():sys.exit('DimLinux-0.1.iso already exists')
    print('Checking DimLinux 0.2 ISO...',flush=True)
    if not base.exists() or digest(base)!='81122b048a9673cfc273c252e50d4b5e1a1b9857cdd72863751893dbc205eac0':
        sys.exit('Missing or incorrect DimLinux 0.2 ISO. See README.md')
    part=Path(str(target)+'.part')
    with base.open('rb') as src,open('data.bin','rb') as patch,part.open('wb') as out:
        for offset,size in json.loads(Path('ranges.json').read_text()):
            reader=src if offset>=0 else patch
            if offset>=0:src.seek(out.tell())
            while size:
                buf=reader.read(min(size,4*1024**2))
                if not buf:sys.exit('Unexpected end of input')
                out.write(buf)
                size-=len(buf)
    if digest(part)!=Path('SHA256SUMS').read_text().split()[0]:sys.exit('ISO checksum mismatch')
    part.rename(target)
    print('OK:',target.resolve())
if __name__=='__main__':main()
