#!/usr/bin/env rx
//! gen: pack: spelet – ut/spelet_svg.html (gen/spelare.rs) + WebGL2-ritning → ut/spelet.html (WebGL, SVG som reserv) och ut/spelet.zip
//! Sidgeneratorn på main rörs inte: den färdiga sidan får en liten genererad WebGL-del, och bildrutan ritas med
//! trianglarna från wasm (src/webgl.rs: gl_bygg, gl_horn_ptr/len, gl_index_ptr) i stället för att SVG-lagren byts.
//! G växlar mellan WebGL och SVG; fps-mätaren (F) visar vilken väg som ritar, och varför WebGL inte startade om den inte
//! gjorde det. Delarna ligger kvar i grafikkortet i två stora buffertar: bara nya delar laddas upp, och hela bilden ritas
//! med ett anrop (WEBGL_multi_draw, matriserna i en textur).
//! use: js

#[path = "../design/matprov.rs"] mod matprov;
#[path = "upplasning_js.rs"] mod upplasning_js;
#[path = "lank_js.rs"] mod lank_js; // länken till en vers: #joh-3-16
#[path = "effekt_skuggor.rs"] mod effekt_skuggor; // regn, eld, ljus … mellan bildens delar (src/effekt.rs)
let sida = read("ut/spelet_svg.html")?;
// WebGL2: ett program (hörn x y + färg, förmultiplicerad alfa), en hörn- och en indexbuffert, ett ritanrop per bild.
// Duken läggs exakt över SVG-bilden (samma 1280 × 720, med svartkanter som viewBox ger) och tar inga musklick.
let gl_js = r#####"
var glPr = null, glBas = null, glKy = null, glPa = false, gl = null, glDuk = null, glEx = null, glU = null, glTex = null, glMt = null, glRader = null, glDid = null, glMulti = null, glVao = null, glHb = null, glIb = null, glVer = -1, glFel = "", glTomVao = null, glDirekt = false, glMts = [], glUpp = [], glRunda = 0, glLage = "", glLogg = { pa: false, rader: [], vaxt: 0, nd: 0, nn: 0, kb: 0, start: 0, forra: 0 };
// delarna ligger i två stora buffertar (hörn, index) och ritas med ett enda anrop per bildruta (WEBGL_multi_draw):
// delens matris hämtas ur en textur med anropets nummer (gl_DrawID). Förut: en buffert och VAO per del, fyra anrop per del.
function glStart(ex) {
  glEx = ex;
  try {
    if (typeof ex.gl_bygg !== "function") { glFel = "wasm saknar gl_bygg"; return; }
    glDuk = document.createElement("canvas");
    glDuk.style.cssText = "position:fixed;pointer-events:none;z-index:5;display:none";
    document.body.appendChild(glDuk);
    gl = glDuk.getContext("webgl2", { antialias: true, premultipliedAlpha: true, alpha: false });
    if (!gl) { glFel = "webbläsaren gav ingen WebGL2"; return; }
    glMulti = gl.getExtension("WEBGL_multi_draw");
    var id = glMulti ? "#extension GL_ANGLE_multi_draw : require\n#define DID gl_DrawID\n" : "uniform int did;\n#define DID did\n";
    var vs = "#version 300 es\n" + id + "in vec2 p; in vec4 c; in vec2 uv; in float gz; uniform vec2 u; uniform int bas; uniform highp sampler2D mt; out vec4 v; out vec3 gr; flat out float kl; out vec2 kp;\nvoid main() { int n = DID + bas; ivec2 k = ivec2((n % 1024) * 2, n / 1024); vec4 m = texelFetch(mt, k, 0); vec4 o = texelFetch(mt, k + ivec2(1, 0), 0); v = c; gr = vec3(uv, gz); vec2 q = vec2(m.x * p.x + m.z * p.y, m.y * p.x + m.w * p.y) + o.xy; kl = o.z; kp = q; gl_Position = vec4(q.x / u.x * 2.0 - 1.0, 1.0 - q.y / u.y * 2.0, 0.0, 1.0); }";
    var fs = "#version 300 es\nprecision highp float; in vec4 v; in vec3 gr; flat in float kl; in vec2 kp; uniform vec4 ky; uniform sampler2D t; uniform float rader; out vec4 o;\nvoid main() { if (kl > 0.5 && (kp.x < ky.x || kp.y < ky.y || kp.x > ky.z || kp.y > ky.w)) { discard; } if (gr.z > -1.5 && gr.z < -0.5) { o = v; } else { float s = gr.z >= 0.0 ? gr.x : length(gr.xy); float rad = gr.z >= 0.0 ? gr.z : -gr.z - 2.0; o = texture(t, vec2(clamp(s, 0.0, 1.0) * (255.0 / 256.0) + 0.5 / 256.0, (rad + 0.5) / rader)) * v.a; } }";
    function skugga(typ, kod) { var s = gl.createShader(typ); gl.shaderSource(s, kod); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { glFel = "skuggare: " + gl.getShaderInfoLog(s); } return s; }
    var pr = gl.createProgram(); gl.attachShader(pr, skugga(gl.VERTEX_SHADER, vs)); gl.attachShader(pr, skugga(gl.FRAGMENT_SHADER, fs));
    gl.bindAttribLocation(pr, 0, "p"); gl.bindAttribLocation(pr, 1, "c"); gl.bindAttribLocation(pr, 2, "uv"); gl.bindAttribLocation(pr, 3, "gz"); gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) { glFel = "program: " + gl.getProgramInfoLog(pr); return; }
    gl.useProgram(pr);
    glU = gl.getUniformLocation(pr, "u"); glDid = gl.getUniformLocation(pr, "did"); glPr = pr; glBas = gl.getUniformLocation(pr, "bas"); glKy = gl.getUniformLocation(pr, "ky");
    // enhet 0: gradienternas färgtabell; enhet 1: delarnas matriser
    glTex = gl.createTexture(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, glTex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    // (2026-12-09) matriserna och uppladdningen i tre omgångar som roteras, skapade en gång och bara skrivna i:
    // förut gjordes texturen och två buffertar om i varje bildruta, och drivrutinen fick städa upp tusentals
    // kasserade resurser (troligen hacken med jämna mellanrum)
    for (var j = 0; j < 3; j++) { glMts.push({ t: null, kap: 0 }); glUpp.push({ h: null, hn: 0, i: null, iN: 0 }); }
    gl.activeTexture(gl.TEXTURE0);
    glRader = gl.getUniformLocation(pr, "rader"); gl.uniform1i(gl.getUniformLocation(pr, "t"), 0); gl.uniform1i(gl.getUniformLocation(pr, "mt"), 1);
    // uppladdningens två buffertar binds först i en egen VAO (en indexbuffert hör till den VAO som är bunden)
    glTomVao = gl.createVertexArray(); gl.bindVertexArray(glTomVao);
    for (var j = 0; j < 3; j++) { var u = glUpp[j]; u.h = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, u.h); u.i = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, u.i); }
    glVao = gl.createVertexArray(); gl.bindVertexArray(glVao);
    glHb = glBuffert(gl.ARRAY_BUFFER, null, ex.gl_kap_horn() * 20); glIb = glBuffert(gl.ELEMENT_ARRAY_BUFFER, null, ex.gl_kap_index() * 4);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    glPa = true; glDuk.style.display = "block";
    var fv = null; try { fv = localStorage.getItem("fps"); } catch (x) {}
    var f = document.getElementById("fps"); if (f && fv !== "0") { f.style.display = "block"; }
    window.addEventListener("keydown", function (e) { if (e.code == "KeyG") { glPa = !glPa; glDuk.style.display = glPa ? "block" : "none"; } });
  } catch (fel) { glFel = String(fel); glPa = false; }
}
// en stor buffert (VAO:n bunden); växer den kopieras det gamla innehållet över i grafikkortet
function glBuffert(mal, gammal, storlek) {
  var b = gl.createBuffer(); gl.bindBuffer(mal, b); gl.bufferData(mal, storlek, gl.DYNAMIC_DRAW);
  if (gammal) { gl.bindBuffer(gl.COPY_READ_BUFFER, gammal.b); gl.bindBuffer(gl.COPY_WRITE_BUFFER, b); gl.copyBufferSubData(gl.COPY_READ_BUFFER, gl.COPY_WRITE_BUFFER, 0, 0, gammal.n); gl.bindBuffer(gl.COPY_READ_BUFFER, null); gl.bindBuffer(gl.COPY_WRITE_BUFFER, null); gl.deleteBuffer(gammal.b); }
  if (mal == gl.ARRAY_BUFFER) {
    // hörnen packade (src/webgl.rs, packa): x y f32, färg 4 byte, u v halva flyttal, g i16 – 20 byte
    gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 20, 0);
    gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.UNSIGNED_BYTE, true, 20, 8);
    gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 2, gl.HALF_FLOAT, false, 20, 12);
    gl.enableVertexAttribArray(3); gl.vertexAttribPointer(3, 1, gl.SHORT, false, 20, 16);
  }
  return { b: b, n: storlek };
}
// skärpan: 1 högsta (standard, hans ord 2026-12-23: "Sätt högsta kvalité som standard"), 0 skarp, 2 automatisk (sänker upplösningen när bilder kommer sent, som förut)
var skNiva = 1, skUtan = false, skMax = 4096, skVill = 0, skEgna = 0, SK = ["skarp", "högsta", "automatisk"]; try { skNiva = parseInt(localStorage.getItem("skarpa2") || "1") % 3 || 0; } catch (x) {}
function skByt() { skNiva = [2, 0, 1][skNiva]; glSkala = 1; fxOskAuto = true; try { localStorage.setItem("skarpa2", String(skNiva)); } catch (x) {} skText(); }
function skText() { var b = document.getElementById("i_skarpa"); if (b) { b.textContent = SK[skNiva]; } var m = document.getElementById("i_skarpa_matt"); if (m && gl && glPa) { m.textContent = "Bilden ritas med " + glDuk.width + " av skärmens " + skEgna + " bildpunkter, kantutjämning " + gl.getParameter(gl.SAMPLES) + "×, täthet " + (window.devicePixelRatio || 1).toFixed(2); } }
// en gång i sekunden: är duken som den ska? Rättar det som kan bli fel när man zoomar i webbläsaren eller flyttar fönstret till en annan skärm
function skKoll() {
  if (!gl || !glPa) { return; } skMax = Math.min(5120, gl.getParameter(gl.MAX_RENDERBUFFER_SIZE)); skUtan = gl.getParameter(gl.SAMPLES) < 2;
  var s = glDuk.style; if (s.imageRendering != "auto") { s.imageRendering = "auto"; } if (s.transform || s.willChange) { s.transform = ""; s.willChange = ""; }
  if (skVill && glDuk.width != skVill) { glLage = ""; glDuk.width = 1; } skText();
}
window.addEventListener("resize", function () { glLage = ""; });
window.addEventListener("load", function () { skText(); setInterval(skKoll, 1000); var b = document.getElementById("i_skarpa"); if (b) { b.addEventListener("click", function () { skByt(); setTimeout(skText, 100); b.blur(); }); } });
// djuposkärpan av och på: knappen i inställningarna och tangenten B
function oskByt() { fxOskPa = !fxOskPa; fxOskAuto = true; try { localStorage.setItem("oskarpa", fxOskPa ? "1" : "0"); } catch (x) {} oskText(); }
function oskText() { var b = document.getElementById("i_osk"); if (b) { b.textContent = fxOskPa ? "på" : "av"; } }
window.addEventListener("keydown", function (e) { if (e.code == "KeyB" && !e.repeat && !e.metaKey && !e.ctrlKey && !(e.target.closest && e.target.closest("input, textarea"))) { oskByt(); } });
window.addEventListener("load", function () { oskText(); var b = document.getElementById("i_osk"); if (b) { b.addEventListener("click", function () { oskByt(); b.blur(); }); } });
function glRita() {
  try {
    var film = document.getElementById("film"); var r = film.getBoundingClientRect();
    // viewBox 1280 × 720 mitt i rutan (som SVG:n), skarpt på skärmar med högre upplösning
    var k = Math.min(r.width / 1280, r.height / 720); var bw = 1280 * k, bh = 720 * k;
    var x0 = r.left + (r.width - bw) / 2, y0 = r.top + (r.height - bh) / 2;
    // 2026-12-22: aldrig fler bildpunkter än i 144-versionen (17e5700), där bilden var högst 1280 bred; större fönster sträcker bilden
    // (2026-12-22, kväll) taket på 1280 är borta: på en skärm med vanlig pixeltäthet sträcktes en liten bild ut över hela fönstret, och det
    // syntes som grova pixlar. Nu ritas skärmens egna bildpunkter (högst 2560 breda), och glSkalaBild går ner mot 1280 bara om det blir sent.
    // Duken läggs på hela bildpunkter: en duk som hamnar mellan två bildpunkter blir suddig av webbläsaren.
    var px = window.devicePixelRatio || 1; x0 = Math.round(x0 * px) / px; y0 = Math.round(y0 * px) / px; var fulla = Math.round(bw * px); bw = fulla / px; bh = Math.round(bh * px) / px;
    // skärpan (2026-12-23): alltid skärmens egna bildpunkter, om man inte valt Automatisk. Extra skarp, och skärmar utan kantutjämning: 1,5 gånger fler
    glFull = Math.min(fulla, 3840); var W = Math.round(glFull * (skNiva == 2 ? glSkala : (skNiva == 1 || skUtan ? Math.min(1.5, skMax / glFull) : 1))), H = Math.round(W * bh / bw);
    skVill = W; skEgna = fulla;
    if (glDuk.width != W || glDuk.height != H) { glDuk.width = W; glDuk.height = H; if (glEx.gl_pixlar) glEx.gl_pixlar(W / 1280); }
    if (gl.drawingBufferWidth < W) { W = gl.drawingBufferWidth; H = gl.drawingBufferHeight; } // webbläsaren gav en mindre duk
    // stilen bara när läget ändrats (varje skrivning gör sidans layout ogiltig)
    var lage = x0 + "," + y0 + "," + bw + "," + bh;
    if (lage != glLage) { glLage = lage; glDuk.style.left = x0 + "px"; glDuk.style.top = y0 + "px"; glDuk.style.width = bw + "px"; glDuk.style.height = bh + "px"; }
    var nd = glEx.gl_bygg(), nf = glEx.gl_fx();
    gl.bindVertexArray(glVao);
    // buffertarna växer om delarna inte längre får plats
    var kh = glEx.gl_kap_horn() * 20, ki = glEx.gl_kap_index() * 4;
    if (kh > glHb.n) { glHb = glBuffert(gl.ARRAY_BUFFER, glHb, kh); }
    if (ki > glIb.n) { glIb = glBuffert(gl.ELEMENT_ARRAY_BUFFER, glIb, ki); }
    // nya delar in på sina platser (minnet läses efter gl_bygg: det kan ha vuxit)
    var mem = glEx.memory.buffer;
    var nn = glEx.gl_nya();
    if (glDirekt) {
      // direkt: varje ny del skrivs på sin plats (drivrutinen kan behöva vänta på bilden som ritas ur bufferten)
      gl.bindBuffer(gl.ARRAY_BUFFER, glHb.b);
      for (var i = 0; i < nn; i++) {
        gl.bufferSubData(gl.ARRAY_BUFFER, glEx.gl_ny_horn_off(i) * 20, new Uint32Array(mem, glEx.gl_ny_horn_ptr(i), glEx.gl_ny_horn_len(i)));
      }
    } else if (nn > 0) {
      // kopia: allt nytt i två nya små buffertar (ett anrop var), sedan kopierar grafikkortet delarna på plats i sin egen ordning
      // omgången som användes för tre bilder sedan (grafikkortet är klart med den); växer bara när den inte räcker
      var u = glUpp[glRunda % 3], hl = glEx.gl_upp_h_len(), il = glEx.gl_upp_i_len();
      gl.bindVertexArray(glTomVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, u.h); if (hl * 4 > u.hn) { u.hn = Math.max(hl * 4, u.hn * 2, 65536); gl.bufferData(gl.ARRAY_BUFFER, u.hn, gl.DYNAMIC_DRAW); glLogg.vaxt++; }
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, new Uint32Array(mem, glEx.gl_upp_h_ptr(), hl));
      // (2026-12-14) ingen indexbuffert längre: delarna är triangellistor och ritas med drawArrays (src/webgl.rs, DelNat)
      gl.bindVertexArray(glVao);
      var glUh = u.h, glUi = u.i;
      gl.bindBuffer(gl.COPY_READ_BUFFER, glUh); gl.bindBuffer(gl.COPY_WRITE_BUFFER, glHb.b);
      for (var i = 0; i < nn; i++) { gl.copyBufferSubData(gl.COPY_READ_BUFFER, gl.COPY_WRITE_BUFFER, glEx.gl_ny_horn_fran(i) * 20, glEx.gl_ny_horn_off(i) * 20, glEx.gl_ny_horn_len(i) * 4); }
      gl.bindBuffer(gl.COPY_READ_BUFFER, null); gl.bindBuffer(gl.COPY_WRITE_BUFFER, null);
    }
    gl.viewport(0, 0, W, H); gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT);
    // skriftrullens ruta (src/referens.rs): delarna av scenen i rullen klipps där i skuggaren, effekterna ritas i en egen vy
    var ky = new Float32Array(mem, glEx.gl_klipp_ptr(), 4), kx0 = ky[0], ky0 = ky[1], kx1 = ky[2], ky1 = ky[3];
    gl.uniform2f(glU, 1280, 720); gl.uniform4f(glKy, kx0, ky0, kx1, ky1);
    var rader = glEx.gl_tabell_rader();
    var ver = glEx.gl_tabell_ver();
    if (rader > 0 && ver != glVer) { gl.activeTexture(gl.TEXTURE0); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, rader, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(mem, glEx.gl_tabell_ptr(), rader * 1024)); glVer = ver; }
    gl.uniform1f(glRader, Math.max(rader, 1));
    // delarnas matriser (a b c d e f): två punkter per del, 1024 delar per rad
    var mr = glEx.gl_mat_rader();
    var mt = glMts[glRunda % 3];
    gl.activeTexture(gl.TEXTURE1);
    if (mr > mt.kap) {
      // en ny textur bara när raderna inte räcker (fast storlek, texStorage2D); annars skrivs den gamla
      if (mt.t) { gl.deleteTexture(mt.t); }
      mt.kap = Math.max(mr, mt.kap * 2, 2); mt.t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, mt.t);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, 2048, mt.kap); glLogg.vaxt++;
    } else { gl.bindTexture(gl.TEXTURE_2D, mt.t); }
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, 2048, mr, gl.RGBA, gl.FLOAT, new Float32Array(mem, glEx.gl_mat_ptr(), mr * 8192));
    gl.activeTexture(gl.TEXTURE0);
    glRunda++;
    glLogg.nd = nd; glLogg.nn = nn; glLogg.kb = (glEx.gl_upp_h_len() + glEx.gl_upp_i_len()) * 4 / 1024;
    // bildrutans delar i målarordning
    var off = new Int32Array(mem, glEx.gl_off_ptr(), nd), antal = new Int32Array(mem, glEx.gl_n_ptr(), nd);
    // off = första hörnet, antal = hörn (triangellistor; inget index som webbläsaren måste läsa tillbaka och kontrollera)
    // delarna från a till b; gl_DrawID börjar om på 0 i varje anrop, därför bas
    function delar_till(a, b) { if (b <= a) { return; } if (glMulti) { gl.uniform1i(glBas, a); glMulti.multiDrawArraysWEBGL(gl.TRIANGLES, off, a, antal, a, b - a); } else { gl.uniform1i(glBas, 0); for (var i = a; i < b; i++) { gl.uniform1i(glDid, i); gl.drawArrays(gl.TRIANGLES, off[i], antal[i]); } } }
    // effekterna (src/effekt.rs) ritas på sin plats mellan delarna: anropet delas där
    var vid = 0;
    if (nf > 0) { fxBild(mem); var fx = new Uint32Array(mem, glEx.gl_fx_ptr(), nf * 5);
      function fx_till(a, b) { for (var i = a; i < b; i++) { var p = Math.min(fx[i * 5], nd); if (p > vid) { gl.useProgram(glPr); gl.bindVertexArray(glVao); delar_till(vid, p); vid = p; } var so = fx[i * 5 + 1]; if (so & 16) { var e = W / 1280, vx = Math.round(kx0 * e), vy = Math.round(H - ky1 * e), vb = Math.round((kx1 - kx0) * e), vh = Math.round((ky1 - ky0) * e); gl.viewport(vx, vy, vb, vh); gl.enable(gl.SCISSOR_TEST); gl.scissor(vx, vy, Math.max(0, vb), Math.max(0, vh)); fxRita(so & 15, fx[i * 5 + 2], fx[i * 5 + 3], fx[i * 5 + 4]); gl.disable(gl.SCISSOR_TEST); gl.viewport(0, 0, W, H); } else { fxRita(so, fx[i * 5 + 2], fx[i * 5 + 3], fx[i * 5 + 4]); } } }
      // djuposkärpan: bakgrunden först i den lilla duken, sedan hela bilden skarp, och på gränsen läggs den lilla mjukt över
      var dg = -1; if (fxOskPa && fxOskAuto) { for (var i = 0; i < nf; i++) { if (fx[i * 5 + 1] == 4) { dg = i; } } }
      if (dg >= 0) { fxDjupMal(W, H); gl.useProgram(glPr); gl.bindVertexArray(glVao); fx_till(0, dg); var dp = Math.min(fx[dg * 5], nd); if (dp > vid) { gl.useProgram(glPr); gl.bindVertexArray(glVao); delar_till(vid, dp); } gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, W, H); vid = 0; fxAntal = 0; fx_till(0, dg); if (dp > vid) { gl.useProgram(glPr); gl.bindVertexArray(glVao); delar_till(vid, dp); vid = dp; } fxDjupLagg(fx[dg * 5 + 4]); }
      fx_till(dg + 1, nf); gl.useProgram(glPr); gl.bindVertexArray(glVao); }
    delar_till(vid, nd);
    gl.bindVertexArray(null);
  } catch (fel) { glFel = String(fel); glPa = false; glDuk.style.display = "none"; }
}
// Mätprovet (menyn): stegen och ritvägarna kommer ur design/matprov.rs (genererat nedan); varje bildruta loggas
var provForra = -3, provVagNu = -1, provRader = [], provDiv = null, provStart = 0;
function provSkylt(text) {
  if (!provDiv) { provDiv = document.createElement("div"); provDiv.style.cssText = "position:fixed;left:50%;top:70px;transform:translateX(-50%);z-index:20;pointer-events:none;background:rgba(20,16,12,.85);color:#f2e6d0;font:16px system-ui,sans-serif;padding:8px 14px;border-radius:6px;max-width:90vw;text-align:center"; document.body.appendChild(provDiv); }
  provDiv.style.display = "block"; provDiv.textContent = text;
}
// (2026-12-10) upplösningen följer grafikkortet: blir för många bilder sena (grafikkortet hinner inte) ritas duken med
// färre bildpunkter, ner till sidans egna (CSS-)bildpunkter och sedan högst till 75 %; finns det marginal går den upp igen.
// Allt ritas fortfarande – bara skärpan ändras. Mätprovet kör alltid i full upplösning.
// (2026-12-22) sent räknas mot SKÄRMENS takt: den snabbaste som setts. Förut mot takten just nu – kom varannan bild för sent
// (144 → 72) såg 72 ut som skärmens egen takt, inget var sent och bildtakten satt fast på 60–70. Hjälper inte lägre skärpa
// är det skärmen som bytt takt (60 Hz, strömspar) eller processorn: då gäller den nya takten, i full skärpa.
var glFull = 1280, glSkala = 1, glSkPer = [], glSkT = 0, glSkVila = 0, glSkTakt = 0, glSkBotten = 0, glSkVanta = 6, glSkHojd = false;
function glSkalaBild(t) {
  if (glSkT && t - glSkT < 250) { glSkPer.push(t - glSkT); } glSkT = t;
  if (glSkPer.length < 72) { return; }
  var s = glSkPer.slice().sort(function (a, b) { return a - b; }); var takt = s[Math.floor(s.length * 0.5)];
  if (!glSkTakt || takt < glSkTakt) { glSkTakt = takt; }
  var sena = glSkPer.filter(function (d) { return d > glSkTakt * 1.6; }).length / glSkPer.length; glSkPer = [];
  var dpr = window.devicePixelRatio || 1; var golv = skNiva == 2 ? Math.min(1, Math.max(1280 / glFull, 0.7)) : 1; // Skarp: upplösningen sänks aldrig, bara djuposkärpan stängs av om det behövs
  if (skNiva != 2) { glSkala = 1; } // 2026-12-15: aldrig under en bildpunkt per CSS-punkt (förut 0,75: pixligt och dålig text vid webbläsarens zoom)
  if (glEx && typeof glEx.prov_steg === "function" && glEx.prov_steg() >= -2) { glSkala = 1; return; }
  if (sena > 0.08) {
    glSkVila = 0;
    // blev det sent direkt efter en höjning: vänta dubbelt så länge till nästa försök, så att skärpan inte går upp och ner
    if (glSkHojd) { glSkVanta = Math.min(240, glSkVanta * 2); glSkHojd = false; }
    if (glSkala > golv + 0.001) { glSkala = Math.max(golv, glSkala * 0.85); glSkBotten = 0; }
    else if (fxOskAuto && glSkBotten == 0) { fxOskAuto = false; glSkBotten = 1; } // räcker inte det stängs djuposkärpan av tills det finns marginal igen
    else { glSkBotten += 1; if (glSkBotten >= 8 && takt > glSkTakt * 1.3) { glSkTakt = takt; glSkBotten = 0; glSkala = 1; } }
  } else if (sena < 0.01) {
    glSkVila += 1; glSkBotten = 0; if (glSkVila >= 2) { glSkHojd = false; }
    if (glSkVila >= glSkVanta && glSkala < 1) { glSkala = Math.min(1, glSkala * 1.1); glSkVila = 0; glSkHojd = true; }
    else if (glSkVila >= glSkVanta && !fxOskAuto) { fxOskAuto = true; glSkVila = 0; glSkHojd = true; }
  }
}
function glProvBild(t, wasm, rit) {
  glLoggBild(t, wasm, rit); glSkalaBild(t);
  if (!glEx || typeof glEx.prov_steg !== "function") { return; }
  var st = glEx.prov_steg();
  if (st == -3) { return; }
  if (st == -2) { var kvar = Math.ceil(glEx.prov_tid()); if (provForra != -2 || kvar != provVagNu) { provVagNu = kvar; provSkylt("Mätprovet börjar om " + kvar + " s. Stäng andra program och rör inte musen eller tangenterna. Provet tar ungefär " + PROV_MIN + " minuter och styr figuren själv."); } provForra = -2; provRader = []; provStart = t; return; }
  if (st == -1) { if (provForra != -1) { provForra = -1; provRapport(); } return; }
  var vag = Math.floor(st / 100), steg = st % 100;
  if (vag != provVagNu) {
    provVagNu = vag; var namn = PROV_VAGAR[vag];
    glDirekt = namn.indexOf("direkt") >= 0;
    if (gl && !glFel) { glPa = namn.indexOf("SVG") != 0; glDuk.style.display = glPa ? "block" : "none"; }
  }
  if (st != provForra) { provForra = st; provSkylt("Mätprov · " + PROV_VAGAR[vag] + " · steg " + (steg + 1) + " av " + PROV_STEG.length + ": " + PROV_STEG[steg][0]); }
  var tid = glEx.prov_tid();
  provRader.push([vag, steg, t - provStart, wasm, rit, tid >= PROV_UPPVARM ? 1 : 0, glPa ? 1 : 0]);
}
// Logg (tangenten L, 2026-12-09): varje bildruta medan man spelar som vanligt – avstånd, spelet, ritningen, nya delar,
// uppladdat, nya resurser i grafikkortet, wasm-minnet och JavaScript-minnet (Chrome). L igen: rapporten att kopiera.
window.addEventListener("keydown", function (e) {
  if (e.code != "KeyL" || e.repeat) { return; }
  if (!glLogg.pa) { glLogg.pa = true; glLogg.rader = []; glLogg.start = performance.now(); provSkylt("Loggar varje bild – spela som vanligt, tryck L igen för att stoppa"); setTimeout(function () { if (provDiv && glLogg.pa) { provDiv.style.display = "none"; } }, 2500); }
  else { glLogg.pa = false; glLoggRapport(); }
});
function glLoggBild(t, wasm, rit) {
  if (!glLogg.pa) { glLogg.forra = t; return; }
  var mb = glEx && glEx.memory ? glEx.memory.buffer.byteLength / 1048576 : 0;
  var hp = performance.memory ? performance.memory.usedJSHeapSize / 1048576 : -1;
  glLogg.rader.push([t - glLogg.start, t - glLogg.forra, wasm, rit, glPa ? glLogg.nd : -1, glPa ? glLogg.nn : -1, glPa ? glLogg.kb : -1, glLogg.vaxt, mb, hp]);
  glLogg.forra = t; glLogg.vaxt = 0;
}
function glLoggRapport() {
  var r = glLogg.rader, ut = [];
  var d = r.map(function (x) { return x[1]; }).slice().sort(function (a, b) { return a - b; }); var takt = d.length ? d[Math.floor(d.length / 2)] : 16.7;
  var sena = r.filter(function (x) { return x[1] > takt * 1.5; });
  ut.push("LOGG " + new Date().toISOString() + " · " + navigator.userAgent);
  ut.push("bilder " + r.length + " · takt (median) " + takt.toFixed(2) + " ms · sena (> 1,5 × takten) " + sena.length + (glFel ? " · WebGL-fel: " + glFel : ""));
  // de sena bilderna med tid: syns ett mönster (var n:e sekund) och vad hände just då?
  ut.push("sena bilder: tid s; avstånd ms; spelet ms; ritning ms");
  for (var i = 0; i < sena.length; i++) { var x = sena[i]; ut.push((x[0] / 1000).toFixed(2) + "; " + x[1].toFixed(1) + "; " + x[2].toFixed(2) + "; " + x[3].toFixed(2)); }
  ut.push("");
  ut.push("rådata: tid ms;avstånd ms;spelet ms;ritning ms;ritanrop;nya delar;uppladdat kB;nya resurser;wasm MB;js MB");
  for (var i = 0; i < r.length; i++) { var x = r[i]; ut.push(x[0].toFixed(1) + ";" + x[1].toFixed(2) + ";" + x[2].toFixed(3) + ";" + x[3].toFixed(3) + ";" + x[4] + ";" + x[5] + ";" + x[6].toFixed(1) + ";" + x[7] + ";" + x[8].toFixed(1) + ";" + x[9].toFixed(1)); }
  visaRapport("Loggen är klar. Kopiera texten (eller spara filen) och skicka den till Claude.", ut.join("\n"), "logg.txt");
}
function provKvantil(a, q) { if (a.length == 0) { return 0; } var i = Math.min(a.length - 1, Math.floor(q * (a.length - 1) + 0.5)); return a[i]; }
function provRapport() {
  var r = [];
  var dbg = gl ? gl.getExtension("WEBGL_debug_renderer_info") : null;
  r.push("MÄTPROV " + new Date().toISOString());
  r.push("webbläsare: " + navigator.userAgent);
  r.push("grafik: " + (gl ? gl.getParameter(dbg ? dbg.UNMASKED_RENDERER_WEBGL : gl.RENDERER) : "ingen WebGL2") + " · multi_draw: " + (glMulti ? "ja" : "nej") + (glFel ? " · WebGL-fel: " + glFel : ""));
  r.push("skärm: " + screen.width + "×" + screen.height + " · pixeltäthet " + (window.devicePixelRatio || 1) + " · upplösning " + Math.round(100 * glDuk.width / Math.max(1, skEgna)) + " % (" + SK[skNiva] + ")" + " · fönster " + innerWidth + "×" + innerHeight + " · duk " + (glDuk ? glDuk.width + "×" + glDuk.height : "-"));
  // bildrutornas avstånd (dt) per steg; skärmens takt = medianen i provets första steg
  var dts = {}, alla = [];
  for (var i = 1; i < provRader.length; i++) { var a = provRader[i], f = provRader[i - 1]; if (a[0] != f[0] || a[1] != f[1] || !a[5]) { continue; } var k = a[0] * 100 + a[1]; (dts[k] = dts[k] || []).push(a[2] - f[2]); }
  var forsta = (dts[0] || []).slice().sort(function (x, y) { return x - y; }); var takt = provKvantil(forsta, 0.5) || 16.7;
  r.push("skärmens takt (median, första steget): " + takt.toFixed(2) + " ms = " + (1000 / takt).toFixed(0) + " Hz; sen bild = mer än 1,5 × takten");
  r.push("");
  r.push("ritväg | steg | bilder/s | median ms | 95 % | 99 % | sämsta | sena | spelet ms | ritning ms | tyngsta arbete ms");
  for (var v = 0; v < PROV_VAGAR.length; v++) { for (var s = 0; s < PROV_STEG.length; s++) {
    var k = v * 100 + s; var d = (dts[k] || []).slice().sort(function (x, y) { return x - y; }); if (d.length == 0) { continue; }
    var sum = 0, sena = 0; for (var i = 0; i < d.length; i++) { sum += d[i]; if (d[i] > takt * 1.5) { sena++; } }
    var w = 0, ri = 0, n = 0, arb = 0; for (var i = 0; i < provRader.length; i++) { var a = provRader[i]; if (a[0] == v && a[1] == s && a[5]) { w += a[3]; ri += a[4]; n++; arb = Math.max(arb, a[3] + a[4]); } }
    r.push(PROV_VAGAR[v] + " | " + PROV_STEG[s][0] + " | " + (1000 * d.length / sum).toFixed(0) + " | " + provKvantil(d, 0.5).toFixed(2) + " | " + provKvantil(d, 0.95).toFixed(2) + " | " + provKvantil(d, 0.99).toFixed(2) + " | " + d[d.length - 1].toFixed(1) + " | " + sena + " | " + (w / n).toFixed(2) + " | " + (ri / n).toFixed(2) + " | " + arb.toFixed(1));
  } }
  r.push("");
  r.push("rådata: ritväg;steg;tid ms;spelet ms;ritning ms;räknas;webgl");
  for (var i = 0; i < provRader.length; i++) { var a = provRader[i]; r.push(a[0] + ";" + a[1] + ";" + a[2].toFixed(2) + ";" + a[3].toFixed(3) + ";" + a[4].toFixed(3) + ";" + a[5] + ";" + a[6]); }
  visaRapport("Mätprovet är klart. Kopiera texten (eller spara filen) och skicka den till Claude.", r.join("\n"), "matprov.txt");
  if (gl && !glFel) { glPa = true; glDuk.style.display = "block"; } glDirekt = false;
}
function visaRapport(rubriktext, text, filnamn) {
  if (provDiv) { provDiv.style.display = "none"; }
  var ruta = document.createElement("div"); ruta.style.cssText = "position:fixed;inset:40px;z-index:30;background:#1f1b18;color:#f2e6d0;font:14px system-ui,sans-serif;padding:14px;border-radius:8px;display:flex;flex-direction:column;gap:8px";
  var rubrik = document.createElement("div"); rubrik.textContent = rubriktext;
  var falt = document.createElement("textarea"); falt.id = "matprov_rapport"; falt.value = text; falt.readOnly = true; falt.style.cssText = "flex:1;font:12px ui-monospace,monospace;background:#120f0d;color:#f2e6d0;border:1px solid #5a4a3a";
  var rad = document.createElement("div"); rad.style.cssText = "display:flex;gap:8px";
  function knapp(namn, gor) { var b = document.createElement("button"); b.textContent = namn; b.addEventListener("click", gor); rad.appendChild(b); return b; }
  var kopiera = knapp("Kopiera", function () { falt.select(); var ok = false; try { if (navigator.clipboard) { navigator.clipboard.writeText(text); ok = true; } else { ok = document.execCommand("copy"); } } catch (e) {} kopiera.textContent = ok ? "Kopierat" : "Markerat – tryck Ctrl/Cmd+C"; });
  knapp("Spara som fil", function () { var a = document.createElement("a"); a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" })); a.download = filnamn; document.body.appendChild(a); a.click(); a.remove(); });
  knapp("Stäng", function () { ruta.remove(); });
  ruta.appendChild(rubrik); ruta.appendChild(falt); ruta.appendChild(rad); document.body.appendChild(ruta);
}

"#####;
// mätprovet: stegens och ritvägarnas namn ur design/matprov.rs (samma tabell som wasm kör)
let steg_js = matprov::STEG.iter().map(|st| format!("[{:?}, {}]", st.namn, st.sek)).collect::<Vec<_>>().join(", ");
let vagar_js = matprov::VAGAR.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", ");
let minuter = (matprov::FORE + matprov::STEG.iter().map(|s| s.sek).sum::<f32>() * matprov::VAGAR.len() as f32) / 60.0;
let gl_js = format!("var PROV_STEG = [{steg_js}], PROV_VAGAR = [{vagar_js}], PROV_UPPVARM = {}, PROV_MIN = {:?};\n{gl_js}", matprov::UPPVARM, format!("{:.1}", minuter).replace('.', ","));
let gl_js = format!("{}\n{}\n{}\n{gl_js}", lank_js::js(), upplasning_js::js(), effekt_skuggor::js());
js_check(&gl_js)?;
// krokarna i den färdiga sidan: wasm startad → glStart; varje bild: WebGL ritar i stället för att SVG-lagren byts
let krokar = [
    ("var ex = r.instance.exports;", "var ex = r.instance.exports; glStart(ex);"),
    // WebGL läser bildens text direkt i wasm-minnet: sidan gör ingen JS-sträng av den (470 kB per bild i stressbanan, skräp)
    ("var s = text(); var t1 = performance.now();", "var s = glPa ? \"\" : text(); var t1 = performance.now();"),
    ("var delar = s.split(\"<!--lager-->\");", "if (glPa) { if (!titel_tacker()) { glRita(); } } else { var delar = s.split(\"<!--lager-->\");"),
    ("matt.per[li] = matt.per[li] + 1; } }", "matt.per[li] = matt.per[li] + 1; } } }"),
    ("button id=\"ovning\"", "button id=\"matprov\">Mätprov (fps, ca 2,5 min)</button><button id=\"ovning\""),
    ("document.getElementById(\"ovning\").addEventListener(", "document.getElementById(\"matprov\").addEventListener(\"click\", function () { meny.style.display = \"none\"; ex.prov_start(); fyll_kapitel(); spela(false); bana = true; }); document.getElementById(\"ovning\").addEventListener("),
    // figurerna som poster till grafikkortet bara när WebGL ritar (src/bild.rs, rita_aktor_gl)
    ("ex.tick(fryst ? 0 : dt, tangenter | pek_bitar() | slapp);", "if (ex.gl_lage) { ex.gl_lage(glPa ? 1 : 0); } ex.tick(fryst ? 0 : dt, tangenter | pek_bitar() | slapp);"),
    ("var t2 = performance.now();", "var t2 = performance.now(); glProvBild(t, t1 - t0, t2 - t1);"),
    ("fps.textContent = Math.round(", "fps.textContent = (glPa ? \"WebGL · \" : (glFel ? \"SVG (WebGL: \" + glFel + \") · \" : \"SVG · \")) + Math.round("),
];
let mut ut = sida.clone();
for (fran, till) in krokar {
    let n = ut.matches(fran).count();
    check!(n == 1, "kroken {fran:?} finns {n} gånger i ut/spelet_svg.html (gen/spelare.rs har ändrats: uppdatera kroken)");
    ut = ut.replacen(fran, till, 1);
}
let Some(i) = ut.find("<script") else { bail!("ingen <script> i sidan") };
ut.insert_str(i, &format!("<script>{gl_js}</script>"));
let ut = ut.replace("Mätprov (fps, ca 2,5 min)", &format!("Mätprov (fps, ca {} min)", format!("{:.1}", minuter).replace('.', ",")));
write("ut/spelet.html", &ut)?;
let _ = std::fs::remove_file("ut/spelet_webgl.html");
let (c, _, e) = sh_full("cd ut && rm -f spelet.zip && zip -q spelet.zip spelet.html")?; check!(c == 0, "zip: {e}");
println!("ut/spelet.html: {} KB (WebGL, G växlar till SVG, F visar fps); ut/spelet.zip {} KB", ut.len() / 1024, std::fs::metadata("ut/spelet.zip")?.len() / 1024);
