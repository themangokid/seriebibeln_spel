#!/usr/bin/env rx
//! gen: pack: WebGL-grenens provsida – ut/spelet.html (byggd av gen/spelare.rs, med grenens wasm) + WebGL2-ritning → ut/spelet_webgl.html
//! Sidgeneratorn på main rörs inte: den färdiga sidan får en liten genererad WebGL-del, och bildrutan ritas med
//! trianglarna från wasm (src/webgl.rs: gl_bygg, gl_horn_ptr/len, gl_index_ptr) i stället för att SVG-lagren byts.
//! G växlar mellan WebGL och SVG; fps-mätaren (F) visar vilken väg som ritar, och varför WebGL inte startade om den inte
//! gjorde det. Delarna ligger kvar i grafikkortet (en buffert per del): bara nya delar laddas upp.
//! use: js

let sida = read("ut/spelet.html")?;
// WebGL2: ett program (hörn x y + färg, förmultiplicerad alfa), en hörn- och en indexbuffert, ett ritanrop per bild.
// Duken läggs exakt över SVG-bilden (samma 1280 × 720, med svartkanter som viewBox ger) och tar inga musklick.
let gl_js = r#####"
var glPa = false, gl = null, glDuk = null, glEx = null, glU = null, glO = null, glM = null, glTex = null, glRader = null, glFel = "", glDelar = new Map();
function glStart(ex) {
  glEx = ex;
  try {
    if (typeof ex.gl_bygg !== "function") { glFel = "wasm saknar gl_bygg"; return; }
    glDuk = document.createElement("canvas");
    glDuk.style.cssText = "position:fixed;pointer-events:none;z-index:5;display:none";
    document.body.appendChild(glDuk);
    gl = glDuk.getContext("webgl2", { antialias: true, premultipliedAlpha: true, alpha: false });
    if (!gl) { glFel = "webbläsaren gav ingen WebGL2"; return; }
    var vs = "#version 300 es\nin vec2 p; in vec4 c; in vec2 uv; in float gz; uniform vec2 u; uniform vec4 m; uniform vec2 o; out vec4 v; out vec3 gr;\nvoid main() { v = c; gr = vec3(uv, gz); vec2 q = vec2(m.x * p.x + m.z * p.y, m.y * p.x + m.w * p.y) + o; gl_Position = vec4(q.x / u.x * 2.0 - 1.0, 1.0 - q.y / u.y * 2.0, 0.0, 1.0); }";
    var fs = "#version 300 es\nprecision highp float; in vec4 v; in vec3 gr; uniform sampler2D t; uniform float rader; out vec4 o;\nvoid main() { if (gr.z > -1.5 && gr.z < -0.5) { o = v; } else { float s = gr.z >= 0.0 ? gr.x : length(gr.xy); float rad = gr.z >= 0.0 ? gr.z : -gr.z - 2.0; o = texture(t, vec2(clamp(s, 0.0, 1.0) * (255.0 / 256.0) + 0.5 / 256.0, (rad + 0.5) / rader)) * v.a; } }";
    function skugga(typ, kod) { var s = gl.createShader(typ); gl.shaderSource(s, kod); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { glFel = "skuggare: " + gl.getShaderInfoLog(s); } return s; }
    var pr = gl.createProgram(); gl.attachShader(pr, skugga(gl.VERTEX_SHADER, vs)); gl.attachShader(pr, skugga(gl.FRAGMENT_SHADER, fs));
    gl.bindAttribLocation(pr, 0, "p"); gl.bindAttribLocation(pr, 1, "c"); gl.bindAttribLocation(pr, 2, "uv"); gl.bindAttribLocation(pr, 3, "gz"); gl.linkProgram(pr);
    if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) { glFel = "program: " + gl.getProgramInfoLog(pr); return; }
    gl.useProgram(pr);
    glU = gl.getUniformLocation(pr, "u"); glO = gl.getUniformLocation(pr, "o"); glM = gl.getUniformLocation(pr, "m");
    glTex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, glTex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    glRader = gl.getUniformLocation(pr, "rader"); gl.uniform1i(gl.getUniformLocation(pr, "t"), 0);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    glPa = true; glDuk.style.display = "block";
    var f = document.getElementById("fps"); if (f) { f.style.display = "block"; }
    window.addEventListener("keydown", function (e) { if (e.code == "KeyG") { glPa = !glPa; glDuk.style.display = glPa ? "block" : "none"; } });
  } catch (fel) { glFel = String(fel); glPa = false; }
}
// en del i grafikkortet: hörn (packade, 20 byte) och index, en VAO; laddas upp en gång
function glNyDel(id, hv, iv) {
  var vao = gl.createVertexArray(); gl.bindVertexArray(vao);
  var vb = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, vb); gl.bufferData(gl.ARRAY_BUFFER, hv, gl.STATIC_DRAW);
  var ib = gl.createBuffer(); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, iv, gl.STATIC_DRAW);
  // hörnen packade (src/webgl.rs, packa): x y f32, färg 4 byte, u v halva flyttal, g i16 – 20 byte
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 20, 0);
  gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.UNSIGNED_BYTE, true, 20, 8);
  gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 2, gl.HALF_FLOAT, false, 20, 12);
  gl.enableVertexAttribArray(3); gl.vertexAttribPointer(3, 1, gl.SHORT, false, 20, 16);
  gl.bindVertexArray(null);
  glDelar.set(id, { vao: vao, vb: vb, ib: ib, n: iv.length });
}
function glRita() {
  try {
    var film = document.getElementById("film"); var r = film.getBoundingClientRect();
    // viewBox 1280 × 720 mitt i rutan (som SVG:n), skarpt på skärmar med högre upplösning
    var k = Math.min(r.width / 1280, r.height / 720); var bw = 1280 * k, bh = 720 * k;
    var x0 = r.left + (r.width - bw) / 2, y0 = r.top + (r.height - bh) / 2;
    var dpr = window.devicePixelRatio || 1; var W = Math.round(bw * dpr), H = Math.round(bh * dpr);
    if (glDuk.width != W || glDuk.height != H) { glDuk.width = W; glDuk.height = H; }
    glDuk.style.left = x0 + "px"; glDuk.style.top = y0 + "px"; glDuk.style.width = bw + "px"; glDuk.style.height = bh + "px";
    var nd = glEx.gl_bygg();
    // delar som försvunnit ut ur grafikkortet, nya delar in (minnet läses efter gl_bygg: det kan ha vuxit)
    var nb = glEx.gl_borta();
    for (var i = 0; i < nb; i++) { var id = glEx.gl_borta_id(i); var p = glDelar.get(id); if (p) { gl.deleteBuffer(p.vb); gl.deleteBuffer(p.ib); gl.deleteVertexArray(p.vao); glDelar.delete(id); } }
    var mem = glEx.memory.buffer;
    var nn = glEx.gl_nya();
    for (var i = 0; i < nn; i++) { glNyDel(glEx.gl_ny_id(i), new Uint32Array(mem, glEx.gl_ny_horn_ptr(i), glEx.gl_ny_horn_len(i)), new Uint32Array(mem, glEx.gl_ny_index_ptr(i), glEx.gl_ny_index_len(i))); }
    gl.viewport(0, 0, W, H); gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(glU, 1280, 720);
    var rader = glEx.gl_tabell_rader();
    if (rader > 0) { gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, rader, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(mem, glEx.gl_tabell_ptr(), rader * 1024)); }
    gl.uniform1f(glRader, Math.max(rader, 1));
    // bildrutans delar i målarordning, var och en förskjuten
    // varje del: id och matris (a b c d e f) – en kroppsdel vrids och flyttas i grafikkortet
    var lista = new Float32Array(mem, glEx.gl_rita_ptr(), nd * 7);
    for (var i = 0; i < nd; i++) { var j = i * 7; var p = glDelar.get(lista[j]); if (!p) { continue; } gl.bindVertexArray(p.vao); gl.uniform4f(glM, lista[j + 1], lista[j + 2], lista[j + 3], lista[j + 4]); gl.uniform2f(glO, lista[j + 5], lista[j + 6]); gl.drawElements(gl.TRIANGLES, p.n, gl.UNSIGNED_INT, 0); }
    gl.bindVertexArray(null);
  } catch (fel) { glFel = String(fel); glPa = false; glDuk.style.display = "none"; }
}
"#####;
js_check(gl_js)?;
// krokarna i den färdiga sidan: wasm startad → glStart; varje bild: WebGL ritar i stället för att SVG-lagren byts
let krokar = [
    ("var ex = r.instance.exports;", "var ex = r.instance.exports; glStart(ex);"),
    ("var delar = s.split(\"<!--lager-->\");", "if (glPa) { glRita(); } else { var delar = s.split(\"<!--lager-->\");"),
    ("matt.per[li] = matt.per[li] + 1; } }", "matt.per[li] = matt.per[li] + 1; } } }"),
    ("fps.textContent = Math.round(", "fps.textContent = (glPa ? \"WebGL · \" : (glFel ? \"SVG (WebGL: \" + glFel + \") · \" : \"SVG · \")) + Math.round("),
];
let mut ut = sida.clone();
for (fran, till) in krokar {
    let n = ut.matches(fran).count();
    check!(n == 1, "kroken {fran:?} finns {n} gånger i ut/spelet.html (gen/spelare.rs har ändrats: uppdatera kroken)");
    ut = ut.replacen(fran, till, 1);
}
let Some(i) = ut.find("<script") else { bail!("ingen <script> i sidan") };
ut.insert_str(i, &format!("<script>{gl_js}</script>"));
write("ut/spelet_webgl.html", &ut)?;
println!("ut/spelet_webgl.html: {} KB (G växlar WebGL/SVG, F visar fps)", ut.len() / 1024);
