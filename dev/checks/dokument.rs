#!/usr/bin/env rx
//! inputs: spel/src/**/*.rs spel/design/*.rs spel/gen/*.rs dev/*.rs LOGG.md CLAUDE.md spel/FASER.md
//! Dokumenten i takt med koden: LOGG.md och spel/FASER.md får inte vara äldre än den senaste kodändringen
//! (senaste incheckningen, eller i dag om det finns oincheckade ändringar i koden). CLAUDE.md ska finnas.
need_file("CLAUDE.md")?;
let (_, andrat, _) = sh_full("git status --porcelain spel/src spel/design spel/gen dev")?;
let kod = if andrat.trim().is_empty() { sh("git log -1 --format=%ad --date=short")?.trim().to_string() } else { sh("date +%F")?.trim().to_string() };
let datum = |text: &str, fore: &str| -> String {
    text.lines().filter_map(|l| l.find(fore).map(|i| l[i + fore.len()..].chars().take(10).collect::<String>()))
        .filter(|d| d.len() == 10 && d.as_bytes()[4] == b'-').max().unwrap_or_default()
};
let logg = datum(&read("LOGG.md")?, "## ");
let faser = datum(&read("spel/FASER.md")?, "läge ");
println!("koden {kod} · LOGG.md {logg} · FASER.md {faser}");
check!(logg >= kod, "LOGG.md ({logg}) släpar efter koden ({kod}): skriv vad användaren bad om och vad som gjordes");
check!(faser >= kod, "spel/FASER.md ({faser}) släpar efter koden ({kod}): uppdatera läget");
