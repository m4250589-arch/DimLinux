use std::{fs,path::Path};
fn read(p:&Path,k:&str)->Option<String>{
    fs::read_to_string(p.join(k)).ok().map(|x|x.trim().to_owned()).filter(|x|!x.is_empty())
}
fn number(p:&Path,k:&str)->Option<u64>{read(p,k)?.parse().ok()}
fn health(p:&Path)->Option<f64>{
    for key in ["energy","charge"] {
        if let (Some(actual),Some(design))=(number(p,&format!("{key}_full")),number(p,&format!("{key}_full_design"))){
            if actual>0 && design>0 {return Some(100.*actual as f64/design as f64)}
        }
    }
    None
}
pub fn batteries(root:&Path)->String{
    let mut lines=Vec::new();
    for e in fs::read_dir(root).into_iter().flatten().flatten(){
        let p=e.path();
        if read(&p,"type").as_deref()!=Some("Battery")||number(&p,"present")==Some(0){continue}
        let state=read(&p,"status").unwrap_or_default();
        lines.push(format!("{}  •  {}",e.file_name().to_string_lossy(),match state.as_str(){
            "Charging"=>"Заряжается","Discharging"=>"Разряжается","Full"=>"Полный заряд",
            "Not charging"=>"Не заряжается",_=>"Статус неизвестен"}));
        if let Some(c)=number(&p,"capacity"){lines.push(format!("Заряд   {c}%"))}
        if let Some(h)=health(&p){lines.push(format!("Полная ёмкость от заводской   {h:.1}%"))}
        if let Some(n)=number(&p,"cycle_count"){lines.push(format!("Циклы   {n}"))}
        if let Some(w)=number(&p,"power_now"){lines.push(format!("Мощность   {:.1} Вт",w as f64/1e6))}
    }
    if lines.is_empty(){return "Система не обнаружила аккумулятор.".into()}
    lines.join("\n")
}
pub fn temperatures(root:&Path)->String{
    let mut lines=Vec::new();
    for e in fs::read_dir(root).into_iter().flatten().flatten(){
        let p=e.path();
        let chip=read(&p,"name").unwrap_or_else(||"Датчик".into());
        for i in 1..=32{
            let Some(t)=read(&p,&format!("temp{i}_input")).and_then(|s|s.parse::<i64>().ok()) else{continue};
            if !(-50000..=160000).contains(&t){continue}
            let label=read(&p,&format!("temp{i}_label")).unwrap_or_else(||format!("#{i}"));
            lines.push(format!("{chip}  •  {label}    {:.1} °C",t as f64/1000.));
        }
    }
    if lines.is_empty(){return "Датчики температуры недоступны.".into()}
    lines.sort();
    lines.join("\n")
}
pub fn cpu()->String{
    let text=fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let model=text.lines().find(|s|s.starts_with("model name")).and_then(|s|s.split_once(':')).map(|(_,v)|v.trim()).unwrap_or("CPU");
    let n=text.lines().filter(|s|s.starts_with("processor")).count();
    let p=Path::new("/sys/devices/system/cpu/cpu0/cpufreq");
    let mut lines=vec![model.to_string(),format!("Логических процессоров   {n}")];
    for (key,label) in [("scaling_driver","Драйвер"),("scaling_governor","Режим CPU 0")]{
        if let Some(v)=read(p,key){lines.push(format!("{label}   {v}"))}
    }
    lines.join("\n")
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn fixtures(){
        let root=std::env::temp_dir().join(format!("dim-check-{}",std::process::id()));
        fs::create_dir(&root).unwrap();
        let p=root.join("BAT0");fs::create_dir(&p).unwrap();
        for (k,v) in [("type","Battery"),("capacity","33"),("energy_full","42000"),("energy_full_design","50000"),("cycle_count","195"),("temp1_input","48500"),("temp2_input","999000")]{fs::write(p.join(k),v).unwrap()}
        assert_eq!(health(&p),Some(84.));
        assert!(batteries(&root).contains("33%"));
        assert!(temperatures(&root).contains("48.5"));
        assert!(!temperatures(&root).contains("999"));
        fs::write(p.join("energy_full_design"),"0").unwrap();
        assert_eq!(health(&p),None);
        fs::write(p.join("charge_full"),"9").unwrap();
        fs::write(p.join("charge_full_design"),"10").unwrap();
        assert_eq!(health(&p),Some(90.));
        fs::write(p.join("present"),"0").unwrap();
        assert!(!batteries(&root).contains("BAT0"));
        fs::remove_dir_all(root).unwrap()
    }
}
