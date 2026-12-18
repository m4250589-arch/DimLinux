import subprocess as sp, pathlib as p,sys,hashlib,tempfile
base,out=sys.argv[1:]
def run(*a): sp.run(a,check=True)
with tempfile.TemporaryDirectory() as d:
    work=p.Path(d)
    files=['boot/grub/grub.cfg','isolinux/live.cfg','md5sum.txt','sha256sum.txt']
    args=[]
    for f in files:args+=['-extract','/'+f,str(work/p.Path(f).name)]
    run('xorriso','-osirrox','on','-indev',base,*args)
    changes={}
    for f in files[:2]:
        path=work/p.Path(f).name
        s=path.read_text().replace('Live system (amd64)','DimLinux 0.1 KDE (amd64)').replace('boot=live components quiet splash','boot=live components live-config.hooks=file:///run/live/medium/live/config-hooks/100-dim hostname=dimlinux locales=ru_RU.UTF-8 keyboard-layouts=us,ru keyboard-options=grp:alt_shift_toggle quiet splash',1)
        assert 'hooks=file:///run/live/medium/live/config-hooks/100-dim' in s
        path.chmod(0o644)
        path.write_text(s)
        changes[f]=path
    run('mksquashfs','root',str(work/'desktop.sfs'),'-all-root','-noappend','-processors','2')
    changes['dim/desktop.sfs']=work/'desktop.sfs'
    changes['live/config-hooks/100-dim']=p.Path('hook')
    for alg in ('md5','sha256'):
        f=alg+'sum.txt'
        path=work/f
        lines=[l for l in path.read_text().splitlines() if not any(l.endswith('  ./'+k) for k in changes)]
        for k,v in changes.items():lines.append(hashlib.new(alg,v.read_bytes()).hexdigest()+'  ./'+k)
        path.chmod(0o644)
        path.write_text('\n'.join(lines)+'\n')
    for f in files[2:]:changes[f]=work/f
    args=[]
    for f,path in changes.items():args+=['-map',str(path),'/'+f]
    run('xorriso','-indev',base,'-outdev',out,*args,'-boot_image','any','replay','-commit','-end')
