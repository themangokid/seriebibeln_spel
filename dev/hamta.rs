#!/usr/bin/env rx
//! use: json
//! Hämtar SVG-bibliotek, emoji-namn (sv/en) och typsnitt direkt från npm-registret
//! till kalla/ (otrustad data: bara läses av gen/bibliotek.rs, körs aldrig).
const PAKET: &[&str] = &[
    "@iconify-json/twemoji", "@iconify-json/fluent-emoji-flat", "@iconify-json/streamline-emojis",
    "@iconify-json/noto", "@iconify-json/game-icons", "@iconify-json/fa6-solid", "@iconify-json/mdi",
    "@iconify-json/ph", "@iconify-json/healthicons", "@iconify-json/openmoji", "emojibase-data", "@fontsource/comic-neue", "@fontsource/eb-garamond",
    // kartan (gen/karta.rs): Natural Earth via world-atlas (land 1:10m) och sane-topojson (floder och sjöar 1:50m), allmän egendom
    "world-atlas", "sane-topojson",
];
need_cmd("curl")?;
need_cmd("tar")?;
let rot = cwd().join("kalla");
mkdir(&rot)?;
for p in PAKET {
    let mapp = rot.join(p.replace('/', "__"));
    if exists(&mapp.join("package.json")) { println!("{p:<36} finns"); continue; }
    let meta = sh!("curl -sfL {}", quote(&format!("https://registry.npmjs.org/{p}/latest")))?;
    let v: Value = from_json(&meta)?;
    let url = v["dist"]["tarball"].as_str().context("tarball saknas")?.to_string();
    let tgz = rot.join(format!("{}.tgz", p.replace('/', "__")));
    run!("curl -sfL -o {} {}", quote(&tgz.s()), quote(&url))?;
    mkdir(&mapp)?;
    run!("tar -xzf {} -C {} --strip-components=1", quote(&tgz.s()), quote(&mapp.s()))?;
    rm(&tgz)?;
    println!("{p:<36} {}", v["version"].as_str().unwrap_or("?"));
}
check!(exists(&rot.join("@iconify-json__twemoji/icons.json")));
check!(exists(&rot.join("emojibase-data/sv/data.json")));
check!(exists(&rot.join("@fontsource__comic-neue/files/comic-neue-latin-700-normal.woff")));
