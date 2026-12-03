//! Gör en serieverk-sida (en ruta) importerbar i KLAD: tar bort clipPath (KLAD ritar den som svart yta),
//! sidnumret och kontur-filtret, och beskär viewBox till rutan.  rx dev/klad/panel_till_klad.rs IN.svg UT.svg
let a: Vec<String> = std::env::args().collect();
let mut s = std::fs::read_to_string(&a[1])?;
// tar bort från `from` till och med första `to` EFTER from
fn cut(s: &mut String, from: &str, to: &str) -> bool {
    if let Some(i) = s.find(from) {
        let b = i + from.len();
        let slut = if to.is_empty() { Some(b) } else { s[b..].find(to).map(|j| b + j + to.len()) };
        if let Some(e) = slut { s.replace_range(i..e, ""); return true; }
    }
    false
}
check!(cut(&mut s, "<clipPath", "</clipPath>"), "ingen clipPath");
while cut(&mut s, " clip-path=\"", "\"") {}
while cut(&mut s, "<text x=\"966\"", "</text>") {}
while cut(&mut s, " filter=\"url(#kontur)\"", "") {}
s = s.replacen("viewBox=\"0 0 1000 1414\" width=\"1000\" height=\"1414\"", "viewBox=\"34 34 932 1346\" width=\"932\" height=\"1346\"", 1);
// KLAD tappar fill="none" (blir svart): genomskinlig färg i stället
s = s.replace("fill=\"none\"", "fill=\"#00000000\"");
// himlens gradient är i objectBoundingBox-enheter; KLAD tar dem som px
s = s.replace("x2=\"0\" y2=\"1\">", "gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1346\">");
check!(!s.contains("clipPath") && !s.contains("clip-path"), "clip kvar");
std::fs::write(&a[2], &s)?;
println!("{} -> {} ({} B)", a[1], a[2], s.len());
