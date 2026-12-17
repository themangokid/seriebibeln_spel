#!/usr/bin/env rx
//! Bygger det privata repot `seriebibeln_data` (2026-12-17, GitHub Actions): det som inte får ligga i det publika repot –
//! bibeltexten och allt härlett ur den (../bibel/data, manus, kalla/usx, kalla/tex, kalla/srb.pdf) och användarens egna
//! verktyg rx och rsk – i en mapp med git, klar att pusha. Workflowet (dev/actions.rs) checkar ut det som ../bibel.
//! De öppna källorna (kalla/oppna) är inte med: de hämtas från sina egna repon (dev/hamta_kallor.rs).
//! Kör: rx dev/data_repo.rs [MÅLMAPP]   (standard: ../seriebibeln_data) → också MÅLMAPP.zip
need_cmd("git")?;
need_cmd("zip")?;
let mal = PathBuf::from(arg(0).unwrap_or("../seriebibeln_data".into()));
let bibel = PathBuf::from("../bibel");
check!(exists(&bibel.join("data/verser.tsv")), "../bibel saknas – kör från serieverk/ på datorn där bibeln finns");
if exists(&mal) { rm(&mal)?; }
mkdir(&mal)?;
for d in ["data", "manus", "kalla/usx", "kalla/tex", "kalla/srb.pdf"] {
    let fran = bibel.join(d);
    if exists(&fran) { cp(&fran, &mal.join(d))?; println!("{d:<16} kopierad"); } else { println!("{d:<16} finns inte – hoppar över"); }
}
// verktygen: källkoden utan byggen
let hem = PathBuf::from(env("HOME").context("HOME")?);
for (namn, fran) in [("rx", hem.join(".rx/src")), ("rsk", hem.join(".rsk/src"))] {
    check!(exists(&fran.join("VERSION")), "{namn} saknas i {}", fran.s());
    let till = mal.join("verktyg").join(namn);
    cp(&fran, &till)?;
    // inga byggen eller git-mappar följer med
    let bort: BTreeSet<PathBuf> = walk(&till)?.into_iter().filter_map(|p| { let s = p.s(); ["/target/", "/.git/"].iter().find_map(|m| s.find(m).map(|i| PathBuf::from(&s[..i + m.len() - 1]))) }).collect();
    for t in bort { if exists(&t) { rm(&t)?; } }
    println!("verktyg/{namn:<9} {}", read(&fran.join("VERSION"))?.trim());
}
write(&mal.join("README.md"), "# seriebibeln_data (privat)\n\nDet som inte får ligga i det publika repot `seriebibeln_spel`: bibeltexten och allt härlett ur den, och verktygen rx och rsk.\nByggt av `dev/data_repo.rs` i spelets repo. GitHub Actions checkar ut det här repot som `../bibel` (nyckeln `BIBEL_TOKEN`).\n\n**Håll repot privat.** Bibeltexten är upphovsrättsskyddad; användaren har tillstånd att använda den, inte att sprida den.\n")?;
let g = |c: &str| sh!("cd {} && {c}", quote(&mal.s()));
g("git init -q -b main")?;
g("git add -A")?;
g("git -c user.name=serieverk -c user.email=serieverk@users.noreply.github.com commit -q -m 'Bibeltexten, talardatan, manus och verktygen (rx, rsk)'")?;
let zipfil = PathBuf::from(format!("{}.zip", mal.s()));
if exists(&zipfil) { rm(&zipfil)?; }
sh!("cd {} && zip -q -r {} {}", quote(&mal.parent().unwrap().s()), quote(&zipfil.name()), quote(&mal.name()))?;
let mb = |p: &PathBuf| std::fs::metadata(p).map(|m| m.len() as f64 / 1e6).unwrap_or(0.0);
println!("data_repo: {} (git, en incheckning) och {} ({:.0} MB)", mal.s(), zipfil.s(), mb(&zipfil));
