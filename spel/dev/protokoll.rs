#!/usr/bin/env rsk
//! Ritar protokollets diagram: tar mermaid-blocket ur PROTOKOLL.md (den enda källan) → ut/protokoll/protokoll.mmd
//! → kit (Mermaid) → ut/protokoll/protokoll.html, kontrollerar sidan i webbläsaren och tar en skärmbild.
let md = read("PROTOKOLL.md")?;
let block = code_blocks(&md).into_iter().find(|b| b.lang == "mermaid").context("inget mermaid-block i PROTOKOLL.md")?;
let mut k = Kit::new("ut/protokoll")?;
k.add("protokoll.mmd", &block.code)?;
k.build()?;
k.verify()?;
let bild = k.shot("protokoll.html")?;
println!("ut/protokoll/protokoll.html · skärmbild {}", bild.s());
