//! Manus som data: en boks rader (vers → delar: berättelse/replik, talare, ordagrann text) i ett enkelt textformat,
//! så att spelet i webbläsaren kan ladda vilken bok som helst utan att den kompileras in.
//! Format: en rad "K:V" per vers, sedan en rad per del: TAB slag TAB talare TAB text (radbrytning i texten som \n).
//! Texten passerar oförändrad (fram och tillbaka ger exakt samma sträng; testet nedan).

pub type Rad = (u32, u32, Vec<(String, String, String)>);

pub fn skriv(rader: &[Rad]) -> String {
    let mut s = String::new();
    for (k, v, delar) in rader {
        s.push_str(&format!("{k}:{v}\n"));
        for (slag, vem, text) in delar {
            assert!(!text.contains('\\') && !text.contains('\t') && !vem.contains('\t'), "{k}:{v}: tecken som formatet inte bär");
            s.push_str(&format!("\t{slag}\t{vem}\t{}\n", text.replace('\n', "\\n")));
        }
    }
    s
}

pub fn las(text: &str) -> Vec<Rad> {
    let mut ut: Vec<Rad> = vec![];
    for l in text.lines() {
        if let Some(d) = l.strip_prefix('\t') {
            let mut c = d.splitn(3, '\t');
            let (slag, vem, txt) = (c.next().unwrap_or(""), c.next().unwrap_or(""), c.next().unwrap_or(""));
            if let Some(r) = ut.last_mut() { r.2.push((slag.into(), vem.into(), txt.replace("\\n", "\n"))); }
        } else if let Some((k, v)) = l.split_once(':') {
            if let (Ok(k), Ok(v)) = (k.trim().parse(), v.trim().parse()) { ut.push((k, v, vec![])); }
        }
    }
    ut
}

#[cfg(test)]
mod test {
    #[test]
    fn fram_och_tillbaka() {
        let r = vec![(1, 1, vec![("ber".to_string(), String::new(), "I begynnelsen\nskapade".to_string())]), (3, 12, vec![("tal".into(), "Adam".into(), "Kvinnan som du gav mig".into())])];
        assert_eq!(super::las(&super::skriv(&r)), r);
    }
}
