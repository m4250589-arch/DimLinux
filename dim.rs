mod laptop;
use std::{env,ffi::{CString,c_char,c_void},process::Command};
type W = *mut c_void;
extern "C" {
    fn gtk_init_check(argc: W, argv: W) -> i32;
    fn gtk_window_new(kind:i32)->W;
    fn gtk_window_set_title(win:W,text:*const c_char);
    fn gtk_window_set_default_size(win:W,w:i32,h:i32);
    fn gtk_container_set_border_width(win:W,width:u32);
    fn gtk_container_add(win:W,child:W);
    fn gtk_box_new(horizontal:i32,spacing:i32)->W;
    fn gtk_box_pack_start(parent:W,child:W,expand:i32,fill:i32,padding:u32);
    fn gtk_label_new(text:*const c_char)->W;
    fn gtk_label_set_markup(label:W,text:*const c_char);
    fn gtk_label_set_xalign(label:W,x:f32);
    fn gtk_button_new_with_label(text:*const c_char)->W;
    fn gtk_widget_set_size_request(w:W,width:i32,height:i32);
    fn gtk_widget_show_all(w:W);
    fn gtk_main();
    fn gtk_main_quit();
    fn g_signal_connect_data(obj:W,event:*const c_char,cb:extern "C" fn(W,W),data:W,free:W,flags:i32)->u64;
}
const APPS: &[(&str,&str,&[&str])] = &[
    ("Интернет","firefox-esr",&[]),("Файлы","dolphin",&[]),("Приложения","plasma-discover",&[]),
    ("Параметры KDE","systemsettings",&[]),("Терминал","konsole",&[]),("Текстовый редактор","kate",&[]),
    ("Сеть","nmcli",&["device","status"]),("Видеокарты","lspci",&["-nnk"]),("Накопители","lsblk",&["-o","NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS"]),
    ("Аккумулятор","",&[]),("Температуры","",&[]),("Процессор","",&[])
];
fn output(program:&str,args:&[&str])->String{
    match Command::new(program).args(args).output(){
        Ok(o)=>String::from_utf8_lossy(if o.status.success(){&o.stdout}else{&o.stderr}).trim().to_string(),
        Err(e)=>format!("{program} — {e}")
    }
}
fn report(index:usize)->String{
    match index {
        9=>return laptop::batteries(std::path::Path::new("/sys/class/power_supply")),
        10=>return laptop::temperatures(std::path::Path::new("/sys/class/hwmon")),
        11=>return laptop::cpu(),
        _=>()
    }
    let (_,program,args)=APPS[index];
    let s=output(program,args);
    if index!=7{return s}
    let mut keep=false;
    let mut gpu=Vec::new();
    for line in s.lines(){
        if !line.starts_with(char::is_whitespace){
            keep=["VGA","3D controller","Display controller"].iter().any(|k|line.contains(k));
        }
        if keep {gpu.push(line)}
    }
    if gpu.is_empty(){return s}
    gpu.join("\n")
}
fn info()->String{
    let ram=std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb=ram.split_whitespace().nth(1).and_then(|v|v.parse::<f64>().ok()).unwrap_or_default();
    format!("Linux {}    •    {:.1} ГиБ ОЗУ",output("uname",&["-r"]),kb/1048576.)
}
extern "C" fn quit(_:W,_:W){unsafe{gtk_main_quit()}}
extern "C" fn click(_:W,data:W){
    let i=data as usize;
    let (label,app,args)=APPS[i];
    let result=if i>=6{report(i)}else{
        match Command::new(app).args(args).spawn(){Ok(_)=>return,Err(e)=>e.to_string()}
    };
    let _=Command::new("kdialog").args(["--title",label,"--msgbox",&result]).spawn();
}
fn c(s:&str)->CString{CString::new(s).unwrap()}
fn main(){
    if env::args().nth(1).as_deref()==Some("--laptop"){
        for i in 9..APPS.len(){println!("{}\n{}\n",APPS[i].0,report(i))}
        return
    }
    if env::args().nth(1).as_deref()==Some("--info"){
        println!("{}",info());
        for i in 6..APPS.len(){println!("\n{}\n{}",APPS[i].0,report(i))}
        return
    }
    let null=std::ptr::null_mut();
    unsafe{
        if gtk_init_check(null,null)==0{eprintln!("Запустите dim из KDE или используйте dim --info");return}
        let win=gtk_window_new(0);
        gtk_window_set_title(win,c("DimLinux • Центр управления").as_ptr());
        gtk_window_set_default_size(win,640,475);
        gtk_container_set_border_width(win,28);
        g_signal_connect_data(win,c("destroy").as_ptr(),quit,null,null,0);
        let panel=gtk_box_new(1,12);
        gtk_container_add(win,panel);
        let text=|s:&str|{
            let l=gtk_label_new(std::ptr::null());
            gtk_label_set_markup(l,c(s).as_ptr());
            gtk_label_set_xalign(l,0.);
            gtk_box_pack_start(panel,l,0,0,0);
        };
        text("<span size='xx-large' weight='bold'>DimLinux</span>    0.1   /   KDE Plasma");
        text(&info());
        for j in 0..4{
            if j==2{text("<b>Диагностика</b>")}
            let row=gtk_box_new(0,10);
            gtk_box_pack_start(panel,row,1,1,0);
            for i in j*3..j*3+3{
                let b=gtk_button_new_with_label(c(APPS[i].0).as_ptr());
                gtk_widget_set_size_request(b,170,48);
                gtk_box_pack_start(row,b,1,1,0);
                g_signal_connect_data(b,c("clicked").as_ptr(),click,i as W,null,0);
            }
        }
        if std::path::Path::new("/run/live/medium/live/filesystem.squashfs").exists(){
            text("Live-сессия   •   Сохраните важные файлы на другой носитель.");
        }else{text("Debian 13   •   Открыть центр снова можно командой <b>dim</b>.")}
        gtk_widget_show_all(win);
        gtk_main();
    }
}
