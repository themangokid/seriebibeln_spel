#!/usr/bin/env rx
//! gen: pack: WebGL-grenens provsida – ut/spelet.html (byggd av gen/spelare.rs, med grenens wasm) + WebGL2-ritning → ut/spelet_webgl.html
//! Sidgeneratorn på main rörs inte: den färdiga sidan får en liten genererad WebGL-del, och bildrutan ritas med
//! trianglarna från wasm (src/webgl.rs: gl_bygg, gl_horn_ptr/len, gl_index_ptr) i stället för att SVG-lagren byts.
//! G växlar mellan WebGL och SVG; fps-mätaren (F) visar vilken väg som ritar.
//! use: js

let sida = read("ut/spelet.html")?;
// WebGL2: ett program (hörn x y + färg, förmultiplicerad alfa), en hörn- och en indexbuffert, ett ritanrop per bild.
// Duken läggs exakt över SVG-bilden (samma 1280 × 720, med svartkanter som viewBox ger) och tar inga musklick.
let gl_js = r#####"
var glPa = false, gl = null, glDuk = null, glEx = null, glU = null, glVb = null, glIb = null, glTex = null, glRader = null;
function glStart(ex) {
  glEx = ex;
  if (typeof ex.gl_bygg !== "function") { return; }
  glDuk = document.createElement("canvas");
  glDuk.style.cssText = "position:fixed;pointer-events:none;z-index:5;display:none";
  document.body.appendChild(glDuk);
  gl = glDuk.getContext("webgl2", { antialias: true, premultipliedAlpha: true, alpha: false });
  if (!gl) { return; }
  var vs = "#version 300 es\nin vec2 p; in vec4 c; in vec3 g; uniform vec2 u; out vec4 v; out vec3 gr;\nvoid main() { v = c; gr = g; gl_Position = vec4(p.x / u.x * 2.0 - 1.0, 1.0 - p.y / u.y * 2.0, 0.0, 1.0); }";
  // gradienter: en rad i färgtabellen per gradient; linjär: läget u; radiell: avståndet |(u, v)|
  var fs = "#version 300 es\nprecision highp float; in vec4 v; in vec3 gr; uniform sampler2D t; uniform float rader; out vec4 o;\nvoid main() { if (gr.z > -1.5 && gr.z < -0.5) { o = v; } else { float s = gr.z >= 0.0 ? gr.x : length(gr.xy); float rad = gr.z >= 0.0 ? gr.z : -gr.z - 2.0; o = texture(t, vec2(clamp(s, 0.0, 1.0) * (255.0 / 256.0) + 0.5 / 256.0, (rad + 0.5) / rader)) * v.a; } }";
  function skugga(typ, kod) { var s = gl.createShader(typ); gl.shaderSource(s, kod); gl.compileShader(s); if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) { console.log(gl.getShaderInfoLog(s)); } return s; }
  var pr = gl.createProgram(); gl.attachShader(pr, skugga(gl.VERTEX_SHADER, vs)); gl.attachShader(pr, skugga(gl.FRAGMENT_SHADER, fs));
  gl.bindAttribLocation(pr, 0, "p"); gl.bindAttribLocation(pr, 1, "c"); gl.bindAttribLocation(pr, 2, "g"); gl.linkProgram(pr); gl.useProgram(pr);
  glU = gl.getUniformLocation(pr, "u");
  var vao = gl.createVertexArray(); gl.bindVertexArray(vao);
  glVb = gl.createBuffer(); glIb = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, glVb); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, glIb);
  gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 36, 0);
  gl.enableVertexAttribArray(1); gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 36, 8);
  gl.enableVertexAttribArray(2); gl.vertexAttribPointer(2, 3, gl.FLOAT, false, 36, 24);
  glTex = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, glTex);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  glRader = gl.getUniformLocation(pr, "rader"); gl.uniform1i(gl.getUniformLocation(pr, "t"), 0);
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  glPa = true; glDuk.style.display = "block";
  var f = document.getElementById("fps"); if (f) { f.style.display = "block"; }
  window.addEventListener("keydown", function (e) { if (e.code == "KeyG") { glPa = !glPa; glDuk.style.display = glPa ? "block" : "none"; } });
}
function glRita() {
  var film = document.getElementById("film"); var r = film.getBoundingClientRect();
  // viewBox 1280 × 720 mitt i rutan (som SVG:n), skarpt på skärmar med högre upplösning
  var k = Math.min(r.width / 1280, r.height / 720); var bw = 1280 * k, bh = 720 * k;
  var x0 = r.left + (r.width - bw) / 2, y0 = r.top + (r.height - bh) / 2;
  var dpr = window.devicePixelRatio || 1; var W = Math.round(bw * dpr), H = Math.round(bh * dpr);
  if (glDuk.width != W || glDuk.height != H) { glDuk.width = W; glDuk.height = H; }
  glDuk.style.left = x0 + "px"; glDuk.style.top = y0 + "px"; glDuk.style.width = bw + "px"; glDuk.style.height = bh + "px";
  var n = glEx.gl_bygg();
  var mem = glEx.memory.buffer;
  var hv = new Float32Array(mem, glEx.gl_horn_ptr(), glEx.gl_horn_len());
  var iv = new Uint32Array(mem, glEx.gl_index_ptr(), n);
  gl.viewport(0, 0, W, H); gl.clearColor(1, 1, 1, 1); gl.clear(gl.COLOR_BUFFER_BIT);
  gl.bufferData(gl.ARRAY_BUFFER, hv, gl.STREAM_DRAW); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, iv, gl.STREAM_DRAW);
  gl.uniform2f(glU, 1280, 720);
  var rader = glEx.gl_tabell_rader();
  if (rader > 0) { gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, rader, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(glEx.memory.buffer, glEx.gl_tabell_ptr(), rader * 1024)); }
  gl.uniform1f(glRader, Math.max(rader, 1));
  gl.drawElements(gl.TRIANGLES, n, gl.UNSIGNED_INT, 0);
}
"#####;
js_check(gl_js)?;
// krokarna i den färdiga sidan: wasm startad → glStart; varje bild: WebGL ritar i stället för att SVG-lagren byts
let krokar = [
    ("var ex = r.instance.exports;", "var ex = r.instance.exports; glStart(ex);"),
    ("var delar = s.split(\"<!--lager-->\");", "if (glPa) { glRita(); } else { var delar = s.split(\"<!--lager-->\");"),
    ("matt.per[li] = matt.per[li] + 1; } }", "matt.per[li] = matt.per[li] + 1; } } }"),
    ("fps.textContent = Math.round(", "fps.textContent = (glPa ? \"WebGL · \" : \"SVG · \") + Math.round("),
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
