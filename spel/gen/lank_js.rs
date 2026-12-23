//! Länken till en vers (2026-12-23): sidans adress slutar med #joh-3-16, eller #joh-3-16@4.5 för ett ögonblick 4,5 sekunder in i versen.
//! Förkortningarna kommer ur bokförteckningen (bibel/data/bocker.tsv). När en länk läses duger också hela namnet och bokens id: "1 Mos 1:3",
//! "Första Moseboken 1:3", GEN.1.3. Används av gen/spelare_webgl.rs; sidans krokar står i gen/spelare.rs (lankLas, lankText, lankKopiera).
pub fn js() -> String {
    let bocker = include_str!("../../../bibel/data/bocker.tsv").lines().filter_map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f.len() >= 3 && f[0].len() == 3).then(|| format!("[{:?}, {:?}, {:?}]", f[0], f[1], f[2].trim())) }).collect::<Vec<_>>().join(", ");
    format!("var LANK_BOCKER = [{bocker}];\n{}", r##"
function lankSlat(t) { return t.toLowerCase().replace(/[åä]/g, "a").replace(/ö/g, "o").replace(/[^a-z0-9]/g, ""); }
// adressens slut → [bok, kapitel, vers, sekunder eller null]; null om det inte är en vers
function lankLas(t) {
  try { t = decodeURIComponent(t); } catch (x) {}
  t = t.replace(/^#/, "").replace(/\+/g, " ").normalize("NFC"); var tid = null; var a = t.match(/@\s*(\d+(?:[.,]\d+)?)\s*s?$/); if (a) { tid = parseFloat(a[1].replace(",", ".")); t = t.slice(0, a.index); }
  var m = t.match(/^\s*([123]?[^0-9]+?)[\s.:_-]*(?:(\d+)(?:[\s.:,_-]+(\d+))?)?\s*$/); if (!m) { return null; }
  var n = lankSlat(m[1]); if (!n) { return null; }
  var b = LANK_BOCKER.filter(function (x) { return lankSlat(x[2]) == n || x[0].toLowerCase() == n || lankSlat(x[1]) == n; })[0];
  return b ? [b[0], parseInt(m[2] || "1"), parseInt(m[3] || "1"), tid] : null;
}
function lankText(bok, kap, vers, tid) { var b = LANK_BOCKER.filter(function (x) { return x[0] == bok; })[0]; return b ? "#" + b[2].toLowerCase().replace(/å|ä/g, "a").replace(/ö/g, "o").replace(/\s+/g, "") + "-" + kap + "-" + vers + (tid === undefined || tid === null ? "" : "@" + tid.toFixed(1)) : ""; }
var lankRuta = null, lankKlocka = 0;
function lankSag(text, lank) {
  if (!lankRuta) { lankRuta = document.createElement("div"); lankRuta.id = "lankruta"; lankRuta.setAttribute("role", "status"); lankRuta.style.cssText = "position:fixed;left:50%;bottom:64px;transform:translateX(-50%);z-index:25;background:#1d150e;color:#f2e6d0;border:1px solid #7a5a34;border-radius:8px;padding:10px 16px;font:500 17px 'EB Garamond',serif;max-width:86vw;text-align:center"; document.body.appendChild(lankRuta); }
  lankRuta.textContent = text; if (lank) { var i = document.createElement("div"); i.textContent = lank; i.style.cssText = "margin-top:4px;font:14px ui-monospace,monospace;opacity:.85;overflow-wrap:anywhere;user-select:all;-webkit-user-select:all"; lankRuta.appendChild(i); }
  lankRuta.style.display = "block"; clearTimeout(lankKlocka); lankKlocka = setTimeout(function () { lankRuta.style.display = "none"; }, 5000);
}
function lankKopiera(slut, vad) {
  var lank = location.href.split(/[?#]/)[0] + slut; var lokal = location.protocol == "file:" ? " Den fungerar bara på den här datorn, eftersom spelet är öppnat som en fil." : "";
  function klart(ok) { lankSag(ok ? "Länken till " + vad + " är kopierad." + lokal : "Markera och kopiera länken till " + vad + "." + lokal, lank); }
  function gammalt() { var f = document.createElement("textarea"); f.value = lank; f.style.cssText = "position:fixed;opacity:0"; document.body.appendChild(f); f.select(); var ok = false; try { ok = document.execCommand("copy"); } catch (x) {} f.remove(); klart(ok); }
  if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(lank).then(function () { klart(true); }, gammalt); } else { gammalt(); }
}
"##)
}
