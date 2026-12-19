// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `mix1` linear interpolation (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:61`
/// details: FUNCTIONS.md (mix1).
#[must_use]
pub fn mix1(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Clean-room `hash1` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:47` (Q0619)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash1(n: f64) -> f64 {
    let scaled = n.sin() * 100000.0;
    scaled - scaled.floor()
}

/// Clean-room `hash2` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:48` (Q0620)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash2(px: f64, py: f64) -> f64 {
    let dot = px * 12.9898 + py * 78.233;
    let scaled = dot.sin() * 43758.5453123;
    scaled - scaled.floor()
}

/// Clean-room `hash3` (GLSL shader helper). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:49-51` (Q0621)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn hash3(px: f64, py: f64, offset: f64) -> f64 {
    let dot = px * (12.9898 + offset) + py * (78.233 - offset);
    let scaled = dot.sin() * 43758.5453123;
    scaled - scaled.floor()
}

/// Opaque carrier for a WebGL uniform location — the clean-room stand-in for
/// the `WebGLUniformLocation` object produced by `getUniformLocation`. No
/// fields: the original location is an opaque host object and no part of it
/// is observed, so nothing is fabricated here — the type exists only to route
/// the value produced by the injected lookup into the injected setter
/// unchanged (unit-carrier precedent: `FontClickEvent`, `editor_ops.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UniformLocation;

/// Clean-room `setUniform1f(name, value)`. Original `src/zen/boosts/ZenZapDissolve.sys.mjs:451-454` (doc `:445-450` (Q0637)
/// details: archive/FUNCTIONS_modules_B033.md.
pub fn set_uniform1f(
    name: &str,
    value: f64,
    get_uniform_location: impl FnOnce(&str) -> UniformLocation,
    uniform_1f: impl FnOnce(UniformLocation, f64),
) {
    let loc = get_uniform_location(name);
    uniform_1f(loc, value);
}

/// GLSL `vec2` carrier — the shader-side vector of the original code.
/// The named members are OBSERVED: the original reads `.x`/`.y`
/// (`pixel.x`, `ndc.y` in `toNDC`; `rotated1.x`, `translated.y`,
/// `finalPos.x` in `animatedPosition`). Nothing is fabricated: two f64
/// members, the layout the GLSL value carries (unit-carrier precedent:
/// `UniformLocation`, `BoostEntry`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlVec2 {
    /// The GLSL `.x` component.
    pub x: f64,
    /// The GLSL `.y` component.
    pub y: f64,
}

/// GLSL `vec4` carrier — the return shape of `animatedPosition`
/// (`vec4(finalPos, 0.0, 1.0)`); `main` consumes it as `gl_Position`
/// (`:121`). The named members are OBSERVED: the constructor fills
/// x/y from the computed vector and the z/w LITERALS 0.0/1.0 (probe
/// P4e/P4f pin them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlVec4 {
    /// The GLSL `.x` component.
    pub x: f64,
    /// The GLSL `.y` component.
    pub y: f64,
    /// The GLSL `.z` component — the literal 0.0.
    pub z: f64,
    /// The GLSL `.w` component — the literal 1.0.
    pub w: f64,
}

/// GLSL `mat2` carrier — the rotation matrix of `rotate2D`. The
/// constructor `mat2(c, -s, s, c)` is COLUMN-MAJOR: col0 = (c, -s),
/// col1 = (s, c); the field naming follows the GLSL mathematical
/// layout (mRC = row R, column C): m00 = c, m01 = s, m10 = -s,
/// m11 = c. Probe P2f pins the structure (m01 = -m10, m00 = m11);
/// P2b pins the -0.0 sign of m10 at angle 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat2 {
    /// Row 0, column 0 — the `cos` term.
    pub m00: f64,
    /// Row 0, column 1 — the `+sin` term.
    pub m01: f64,
    /// Row 1, column 0 — the `-sin` term (the -0.0 sign preserved).
    pub m10: f64,
    /// Row 1, column 1 — the `cos` term.
    pub m11: f64,
}

impl Mat2 {
    /// The OBSERVED `mat2 * vec2` op (`animatedPosition` `:93`/`:100`):
    /// x' = m00*vx + m01*vy; y' = m10*vx + m11*vy. The method exists
    /// because the original multiplies the matrix into vectors twice;
    /// no other use is observed (scoping convention).
    #[must_use]
    pub fn mul(&self, v: GlVec2) -> GlVec2 {
        GlVec2 {
            x: self.m00 * v.x + self.m01 * v.y,
            y: self.m10 * v.x + self.m11 * v.y,
        }
    }
}

/// Clean-room `toNDC` (GLSL shader helper — pixel → normalized device
/// coords). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:54-59`
/// (Q0622). The vec2 parameter decomposes into px/py (the `hash2`
/// convention of this file); the uniforms arrive as arguments (the
/// shader globals have no Rust counterpart — the values are the
/// caller's state). The Y-axis FLIP is the GLSL screen convention
/// (larger pixel.y → smaller ndc.y — probe P1d); negatives flow
/// through unclamped (P1e); a zero viewport yields IEEE inf/NaN
/// (P7 — degenerate, documented, not a contract pin).
#[must_use]
pub fn to_ndc(px: f64, py: f64, viewport_width: f64, viewport_height: f64) -> GlVec2 {
    // GLSL: ndc.x = (pixel.x / u_ViewportWidth) * 2.0 - 1.0;
    // GLSL: ndc.y = 1.0 - (pixel.y / u_ViewportHeight) * 2.0;
    GlVec2 {
        x: (px / viewport_width) * 2.0 - 1.0,
        y: 1.0 - (py / viewport_height) * 2.0,
    }
}

/// Clean-room `particlePixelPos` (GLSL shader helper — grid layout).
/// Original `src/zen/boosts/ZenZapDissolve.sys.mjs:64-73` (Q0624).
/// The ONE guard (`cols < 1.0` → clamp to 1.0 — probe P3c) is mirrored
/// as-is; the axis assignment x←col / y←row is pinned (P3e); the row
/// boundary `index == cols` lands on row 1 (P3d); a fractional texture
/// width floors the column count (P6b); a negative index follows the
/// `floor` semantics (P6c — the caller feeds `a_ParticleIndex >= 0`,
/// the math mirrors anyway).
#[must_use]
pub fn particle_pixel_pos(
    index: f64,
    texture_width: f64,
    particle_size: f64,
    texture_left: f64,
    texture_top: f64,
) -> GlVec2 {
    // GLSL: float cols = floor(u_TextureWidth / u_ParticleSize);
    let mut cols = (texture_width / particle_size).floor();
    // GLSL: if(cols < 1.0) cols = 1.0;
    if cols < 1.0 {
        cols = 1.0;
    }
    // GLSL: float row = floor(index / cols);
    let row = (index / cols).floor();
    // GLSL: float col = index - row * cols;
    let col = index - row * cols;
    GlVec2 {
        // GLSL: (col + 0.5) * u_ParticleSize + u_TextureLeft,
        x: (col + 0.5) * particle_size + texture_left,
        // GLSL: (row + 0.5) * u_ParticleSize + u_TextureTop
        y: (row + 0.5) * particle_size + texture_top,
    }
}

/// Clean-room `rotate2D` (GLSL shader helper — the 2D rotation
/// matrix). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:75-79`
/// (Q0625). The column-major `mat2(c, -s, s, c)` orientation makes
/// the multiplication clockwise in the standard math orientation
/// (probe P2e: a small positive angle drives y' negative — the
/// convention recorded, NOT fixed); the -0.0 sign of the m10 term at
/// angle 0 survives the Rust negation (P2b).
#[must_use]
pub fn rotate2_d(angle: f64) -> Mat2 {
    // GLSL: float s = sin(angle);
    // GLSL: float c = cos(angle);
    let s = angle.sin();
    let c = angle.cos();
    // GLSL: return mat2(c, -s, s, c); — column-major (see the type doc).
    Mat2 {
        m00: c,
        m01: s,
        m10: -s,
        m11: c,
    }
}

/// Clean-room `animatedPosition` (GLSL shader helper — the particle
/// motion pipeline). Original `src/zen/boosts/ZenZapDissolve.sys.mjs:82-104`
/// (Q0626). STRAIGHT-LINE composition — the body carries NO branch (the
/// per-branch pins are replaced by the pipeline-stage pins: t=0
/// identity P4a, t=1 full pipeline P4b, active-rotation cases P4f/P4g,
/// midpoint P4h). The `0.52` rotation factor carries the original
/// comment `15 * 2 * (π/180)`; the translation constants are ASYMMETRIC
/// (60.0 x vs 30.0 y — P4d); the intra-module calls (`toNDC`,
/// `rotate2D`, `mix1`) wire DIRECTLY (the B104 intra-cluster precedent
/// — no seams). The vec2 parameter decomposes (the `hash2` convention)
/// → 8 args (the `too_many_arguments` allow — the tools/mod.rs
/// precedent). GPU float precision is host-side — NOT modeled (the
/// f64 convention of this file).
#[allow(clippy::too_many_arguments)]
// The 6.28318 literal is VERBATIM from the original — a TRUNCATED
// 2π (the real TAU is 6.283185307179586...; the substitution would
// be a fidelity bug — the truncation is observable: the probe P4c
// radian is -3.14159, NOT -π). The approx_constant lint is silenced
// for this reason only.
#[allow(clippy::approx_constant)]
#[must_use]
pub fn animated_position(
    px: f64,
    py: f64,
    seed: f64,
    seed2: f64,
    seed3: f64,
    t: f64,
    viewport_width: f64,
    viewport_height: f64,
) -> GlVec4 {
    // GLSL: vec2 base = toNDC(pixelPos);
    let base = to_ndc(px, py, viewport_width, viewport_height);
    // GLSL: float rotation1 = (seed - 0.5) * 0.52; // 15 * 2 * (π/180)
    let rotation1 = (seed - 0.5) * 0.52;
    // GLSL: float rotation2 = (seed2 - 0.5) * 0.52;
    let rotation2 = (seed2 - 0.5) * 0.52;
    // GLSL: float randomRadian = 6.28318 * (seed3 - 0.5);
    let random_radian = 6.28318 * (seed3 - 0.5);
    // GLSL: float translateX = 60.0 * cos(randomRadian) / u_ViewportWidth * 2.0;
    let translate_x = 60.0 * random_radian.cos() / viewport_width * 2.0;
    // GLSL: float translateY = 30.0 * sin(randomRadian) / u_ViewportHeight * 2.0;
    let translate_y = 30.0 * random_radian.sin() / viewport_height * 2.0;
    // GLSL: vec2 rotated1 = rotate2D(rotation1 * t) * base;
    let rotated1 = rotate2_d(rotation1 * t).mul(base);
    // GLSL: vec2 translated = vec2(
    //     mix1(rotated1.x, rotated1.x + translateX, t),
    //     mix1(rotated1.y, rotated1.y + translateY, t),
    // );
    let translated = GlVec2 {
        x: mix1(rotated1.x, rotated1.x + translate_x, t),
        y: mix1(rotated1.y, rotated1.y + translate_y, t),
    };
    // GLSL: vec2 finalPos = rotate2D(rotation2 * t) * (translated - base) + base;
    let shift = GlVec2 {
        x: translated.x - base.x,
        y: translated.y - base.y,
    };
    let rotated_shift = rotate2_d(rotation2 * t).mul(shift);
    // GLSL: return vec4(finalPos, 0.0, 1.0);
    GlVec4 {
        x: rotated_shift.x + base.x,
        y: rotated_shift.y + base.y,
        z: 0.0,
        w: 1.0,
    }
}

// --- Q0641: getElementById (ZenZapDissolve.sys.mjs:538) ---

/// Clean-room port: the zap-dissolve content-root element lookup
/// (`getElementById`, `src/zen/boosts/ZenZapDissolve.sys.mjs:538-540`,
/// Q0641). The `this.content.root` chain is host state — the root
/// hop travels as the injected seam; the `id` forwards VERBATIM
/// (probe E1); the answer returns VERBATIM including `None` (the
/// port NEVER fabricates an element — probe E3) and falsy-but-
/// present `Some(0)` (no `??` here — the pin stays differential —
/// probe E2). FAMILY NOTE: `ZenSelectorComponent.sys.mjs:176`
/// carries the IDENTICAL shape (Q0578 — the same body in the
/// sibling module; both ports keep the canonical name in their OWN
/// modules — the pair never cross-wires under interleaving, probe
/// E5). Probe b169_probe.js E1–E5, P-E.
#[must_use]
pub fn get_element_by_id(
    id: &str,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
) -> Option<u64> {
    // JS: return this.content.root.getElementById(id);
    root_get_element_by_id(id)
}

// --- B254: the ZenZapDissolve compileShader leg (Q0632)
// --- (user-confirmed «Easy-квартет»; the WebGL carrier family —
// --- UniformLocation precedent).

/// Opaque carrier for a WebGL shader object — the clean-room stand-in for
/// the `WebGLShader` produced by `createShader`. No fields: the original
/// object is an opaque host handle and no part of it is observed (the
/// legs route it unchanged), so nothing is fabricated here — the type
/// exists only to route the value produced by the injected create into
/// the injected source/compile/status/info-log/delete legs unchanged
/// (unit-carrier precedent: `UniformLocation`, this file).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shader;

/// Clean-room port: the shader compiler
/// (`#compileShader(gl, source, type)` — `src/zen/boosts/ZenZapDissolve.sys.mjs:285`,
/// Q0632 — size 13, SYNC): `const shader = gl.createShader(type);
/// gl.shaderSource(shader, source); gl.compileShader(shader); if
/// (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) { console.error
/// ("Shader compilation failure:", gl.getShaderInfoLog(shader));
/// gl.deleteShader(shader); return null; } return shader;` — the gl object
/// is HOST-SIDE (the seams carry it); the FOUR-leg order (create →
/// shaderSource → compile → the status check — probe S1) is port-side;
/// the SUCCESS path returns the shader handle (Some — probe S1/S4); the
/// FAILURE path runs the console.error leg with the VERBATIM message
/// "Shader compilation failure:" PORT-SIDE (the info log is the SECOND
/// argument — the read runs BEFORE the error call, probe S2/S3), then the
/// deleteShader leg, then returns None (the JS `return null`); the
/// `gl.COMPILE_STATUS` constant is encapsulated by the status seam
/// (the host knows which parameter to query). The shader handle flows
/// through EVERY leg (probe S5/S6).
#[allow(clippy::too_many_arguments)]
pub fn compile_shader(
    source: &str,
    shader_type: u32,
    create_shader: impl FnOnce(u32) -> Shader,
    shader_source: impl FnOnce(Shader, &str),
    compile: impl FnOnce(Shader),
    get_compile_status: impl FnOnce(Shader) -> bool,
    get_info_log: impl FnOnce(Shader) -> String,
    delete_shader: impl FnOnce(Shader),
    console_error: impl FnOnce(&str, &str),
) -> Option<Shader> {
    // JS: const shader = gl.createShader(type); — FIRST leg (probe S5).
    let shader = create_shader(shader_type);
    // JS: gl.shaderSource(shader, source); — SECOND leg (probe S6).
    shader_source(shader, source);
    // JS: gl.compileShader(shader); — THIRD leg.
    compile(shader);
    // JS: if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) { ... }
    // — the status check (the constant encapsulated by the seam).
    if !get_compile_status(shader) {
        // JS: console.error("Shader compilation failure:", gl.getShaderInfoLog
        //     (shader)); — the info log reads BEFORE the error call (the
        // argument evaluation order); the message VERBATIM port-side
        // (probe S3).
        let log = get_info_log(shader);
        console_error("Shader compilation failure:", &log);
        // JS: gl.deleteShader(shader); — the failure-only leg (probe S4).
        delete_shader(shader);
        // JS: return null;
        return None;
    }
    // JS: return shader; — the success path (probe S1).
    Some(shader)
}

// --- B255: the ZenZapDissolve #requestDraw leg (Q0636)
// --- (user-confirmed «Share-трио + requestDraw»; the SAME file as the
// --- B254 compile_shader port — the WebGL family).

/// Clean-room port: the animation-frame scheduler
/// (`#requestDraw()` — `src/zen/boosts/ZenZapDissolve.sys.mjs:441`, Q0636
/// — size 3, SYNC): `this.#rafId = this.window.requestAnimationFrame(t =>
/// this.#draw(t));` — the SINGLE schedule leg (the folders_ops rAF
/// precedent, `folders_ops.rs:87`: the Box<dyn FnOnce> modelling); the
/// arrow wrapper `t => this.#draw(t)` is the port-side passthrough (the
/// timestamp flows through — probe R3/R5); the draw body is NOT called at
/// schedule time (probe R2 — the host runs it on the frame); the
/// WRITTEN-STATE return (the B251 convention): the rAF handle rides back
/// so the host stores it in `#rafId` (the cancel legs at `:585`/`:621`
/// read it — probe R1/R7). The wrapper below is the ORIGINAL arrow
/// witness (`t => this.#draw(t)`) — clippy's redundant-closure lint is
/// silenced so the witness stays (the B252 #[allow] precedent).
#[allow(clippy::redundant_closure)]
pub fn request_draw(
    draw: impl FnOnce(f64) + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce(f64) + 'static>) -> u64,
) -> u64 {
    // JS: this.#rafId = this.window.requestAnimationFrame(t => this.#draw
    //     (t)); — the schedule leg; the wrapper passes the timestamp through
    // (probe R2/R3); the handle return feeds the #rafId store (probe R1).
    request_animation_frame(Box::new(move |t| draw(t)))
}

// --- B258: the initialize-twins + mouse-trio — this file carries the
// --- Q0628 initialize (the ZapDissolve twin of the B257 Q0574 port).

/// Clean-room port: the dissolve initializer (`initialize()` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:173`, Q0628 — size 11, ASYNC
/// WITH an await: the await leg is HOST-SIDE — the port orchestrates the
/// legs synchronously (the B256 on_update_picker_button_visual precedent)):
/// `if (this.#initialized) { return; } this.#content = this.document
/// .insertAnonymousContent(); this.#content.root.appendChild(this
/// .fragment); await this.#initializeElements(); this.#initialized =
/// true;` — the Q0574 (B257) TWIN with TWO divergences: the guard is
/// SILENT (NO warn leg — probe X1) and there is NO setState leg (probe
/// X3 — the twin divergence witness); the insert leg writes the #content
/// field — the WRITTEN-STATE return carries the handle (the B257
/// convention, probe X4); `.root.appendChild(fragment)` HOST-SIDE
/// (handle-seam — probe X5); the fragment getter (Q0643 — parser-heavy
/// head) rides as the handle PARAMETER; #initializeElements is awaited
/// in JS (the async leg — the host runs it; the port's seam is the
/// synchronous call); the flag write LAST (probe X6). FAMILY NOTE: the
/// canonical name `initialize` is carried by THREE modules (selector_ops
/// Q0574 + zap_overlay_ops Q0647 + this) — the boosts-level re-export
/// stays OFF (the get_element_by_id B169 precedent).
pub fn initialize(
    initialized: bool,
    doc: u64,
    fragment: u64,
    insert_anonymous_content: impl FnOnce(u64) -> u64,
    append_child: impl FnOnce(u64, u64),
    initialize_elements: impl FnOnce(),
    mark_initialized: impl FnOnce(),
) -> Option<u64> {
    // JS: if (this.#initialized) { return; } — the GUARD, SILENT (probe
    // X1; the twin divergence from Q0574: no warn leg).
    if initialized {
        return None;
    }
    // JS: this.#content = this.document.insertAnonymousContent(); — the
    // insert leg; the content handle flows to the append leg (probe X5).
    let content = insert_anonymous_content(doc);
    // JS: this.#content.root.appendChild(this.fragment); — the .root
    // resolution HOST-SIDE (the handle-seam convention).
    append_child(content, fragment);
    // JS: await this.#initializeElements(); — the await HOST-SIDE (the
    // port orchestrates synchronously — the B256 precedent).
    initialize_elements();
    // JS: this.#initialized = true; — the flag write LAST (probe X6).
    mark_initialized();
    // The written-state return (the B257 convention): the content handle
    // for the host's #content field (probe X4).
    Some(content)
}

// --- B260: the ZapDissolve canvas+draw trio (Q0633 + Q0630 + Q0638 —
// --- user-confirmed «ZapDissolve canvas+draw трио»); the WebGL/canvas
// --- family of the compile_shader (B254) + request_draw (B255) ports.

/// Clean-room port: the particle-image reader (`#getImageData(image)` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:305`, Q0633 — size 11, SYNC):
/// `const canvas = this.getElementById("zen-zap-dissolve-canvas")
/// .ownerDocument.createElement("canvas"); canvas.width = image.width;
/// canvas.height = image.height; const context = canvas.getContext("2d");
/// context.drawImage(image, 0, 0); return context.getImageData(0, 0,
/// canvas.width, canvas.height);` — the id leg rides the Q0641 DONE
/// get_element_by_id port DIRECT (the same-module call, the B259
/// precedent — the root seam forwards into it); the id literal
/// «zen-zap-dissolve-canvas» VERBATIM PORT-SIDE (probe G1); the
/// `.ownerDocument` hop + `createElement("canvas")` as seams (the
/// initialize B258 handle-chain precedent — «canvas» VERBATIM, probe
/// G3); the width/height writes = the image dimensions (the HTMLImage
/// Element fields ride as PARAMETERS — the B258 host-extract convention,
/// probe G4/G5); «2d» VERBATIM (probe G6); the drawImage 0,0 literals
/// PORT-SIDE (probe G7); the getImageData read-after-write quirk: JS
/// reads canvas.width/height AFTER the writes — the DOM long semantics
/// make the read-back IDENTICAL to the written values in-domain, the
/// port reuses the written dimensions (no read-back seam — documented,
/// probe G8); the null element THROWS in JS (the `.ownerDocument` on
/// null — the expect documents the TypeError contract, probe G10); the
/// ImageData handle returns VERBATIM (the written-state shape — the seam
/// provides it, NOTHING fabricated, probe G9). NAME NOTE: the
/// get_image_data seam parameter SHADOWS this function's name — scoped
/// to this body (the remove_highlight::get_element_by_id B169 precedent).
#[allow(clippy::too_many_arguments)]
pub fn get_image_data(
    image: u64,
    image_width: u64,
    image_height: u64,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    owner_document: impl FnOnce(u64) -> u64,
    create_element: impl FnOnce(u64, &str) -> u64,
    set_width: impl FnOnce(u64, u64),
    set_height: impl FnOnce(u64, u64),
    get_context_2d: impl FnOnce(u64, &str) -> u64,
    draw_image: impl FnOnce(u64, u64, f64, f64),
    get_image_data: impl FnOnce(u64, f64, f64, u64, u64) -> u64,
) -> u64 {
    // JS: const canvas = this.getElementById("zen-zap-dissolve-canvas")
    //     .ownerDocument.createElement("canvas"); — the Q0641 DONE port
    // DIRECT (the B259 same-module precedent); the null element THROWS
    // in JS (the expect documents the TypeError contract, probe G10).
    let element = get_element_by_id("zen-zap-dissolve-canvas", root_get_element_by_id)
        .expect("get_image_data: the canvas element must exist — the JS THROWS TypeError on null.ownerDocument");
    let owner_doc = owner_document(element);
    let canvas = create_element(owner_doc, "canvas");
    // JS: canvas.width = image.width; canvas.height = image.height; — the
    // image dimensions ride as parameters (probe G4/G5).
    set_width(canvas, image_width);
    set_height(canvas, image_height);
    // JS: const context = canvas.getContext("2d"); — «2d» VERBATIM
    // (probe G6).
    let context = get_context_2d(canvas, "2d");
    // JS: context.drawImage(image, 0, 0); — the 0,0 literals PORT-SIDE
    // (probe G7).
    draw_image(context, image, 0.0, 0.0);
    // JS: return context.getImageData(0, 0, canvas.width, canvas.height);
    // — the read-after-write quirk: the read-back equals the written
    // dimensions (DOM long semantics — probe G8); the handle returns
    // VERBATIM (probe G9).
    get_image_data(context, 0.0, 0.0, image_width, image_height)
}

/// Clean-room port: the canvas resizer (`#resizeCanvasToClientSize
/// (canvas)` — `src/zen/boosts/ZenZapDissolve.sys.mjs:219`, Q0630 —
/// size 14, SYNC): `const width = this.window.innerWidth; const height
/// = this.window.innerHeight; if (canvas.width !== width || canvas.height
/// !== height) { canvas.width = width; canvas.height = height; if
/// (this.#webglContext) { this.#webglContext.viewport(0, 0, width,
/// height); } }` — the innerWidth/innerHeight reads ride as PARAMETERS
/// (the host extracts — the B258 convention); the canvas.width/height
/// reads ride as parameters too (the DOM property reads — same
/// convention); the CONDITION is the STRICT !== disjunction (probe R2/R3:
/// width-OR-height mismatch fires; R7: 0 === 0 matches — silent); the
/// TWO writes + the CONDITIONAL viewport leg (the #webglContext
/// TRUTHINESS — Option<u64>: Some → leg, None → skip — probe R5); the
/// viewport 0,0 literals PORT-SIDE + the dimension values (probe R6);
/// the match case is a SILENT no-op (probe R1). The gl handle type: the
/// viewport seam carries (gl, x, y, w, h) — no casts (the JS numbers
/// ride unchanged in-domain).
#[allow(clippy::too_many_arguments)]
pub fn resize_canvas_to_client_size(
    canvas: u64,
    inner_width: u64,
    inner_height: u64,
    canvas_width: u64,
    canvas_height: u64,
    webgl_context: Option<u64>,
    set_width: impl FnOnce(u64, u64),
    set_height: impl FnOnce(u64, u64),
    viewport: impl FnOnce(u64, u64, u64, u64, u64),
) {
    // JS: if (canvas.width !== width || canvas.height !== height) { — the
    // STRICT !== disjunction (probe R1/R7 boundary: equal dims → SILENT).
    if canvas_width != inner_width || canvas_height != inner_height {
        // JS: canvas.width = width; canvas.height = height; — the writes
        // in source order (probe R2).
        set_width(canvas, inner_width);
        set_height(canvas, inner_height);
        // JS: if (this.#webglContext) { this.#webglContext.viewport(0, 0,
        //     width, height); } — the truthiness guard (probe R5) + the
        // 0,0 literals PORT-SIDE (probe R6).
        if let Some(gl) = webgl_context {
            viewport(gl, 0, 0, inner_width, inner_height);
        }
    }
}

/// Clean-room port: the WebGL frame loop (`#draw(time)` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:461`, Q0638 — size 20, SYNC):
/// `const gl = this.#webglContext; gl.useProgram(this.#program); if
/// (this.#animationStartTime === -1) { this.#animationStartTime = time; }
/// const elapsed = time - this.#animationStartTime; if (elapsed >
/// this.#duration) { this.#resetForNextRun(); return; } gl.clear(gl
/// .COLOR_BUFFER_BIT); this.#setUniform1f("u_ElapsedTime", elapsed); gl
/// .drawArrays(gl.POINTS, 0, this.#particlesCount); this.#requestDraw();`
/// — the #webglContext/#program field reads ride as PARAMETERS (the
/// B258 convention); the useProgram leg FIRST (probe D1); the STRICT
/// === -1 guard (probe D2d: -0.999 does NOT fire; NaN === -1 false —
/// the f64 == agreement); the READ-AFTER-WRITE QUIRK: the guard writes
/// the field to `time`, then elapsed = time - this.#animationStartTime
/// READS THE WRITTEN FIELD → the first-frame elapsed is ALWAYS 0 (time -
/// time), NOT time + 1 (probe D2b — the port models the read-back as
/// the local `time`); the elapsed = time - start f64 arithmetic
/// PORT-SIDE; the STRICT > duration guard → resetForNextRun (the Q0644
/// NS seam — the host wires it) + EARLY RETURN (no tail legs — probe
/// D4; the boundary elapsed == duration → STRICT > FALSE → continue —
/// probe D5; NaN elapsed → false → continue — probe D10); the gl
/// constants ENCAPSULATED by the seams (the compile_shader B254
/// precedent — COLOR_BUFFER_BIT inside clear; the POINTS mode inside
/// draw_arrays; the numeric literal 0 (first) rides PORT-SIDE — probe
/// D7); the «u_ElapsedTime» literal VERBATIM + the elapsed value via
/// the Q0627 DONE set_uniform1f port DIRECT (the same-module call — the
/// two uniform seams forward into it, the B259 precedent; probe D6);
/// the final #requestDraw leg via the Q0636 DONE request_draw port
/// DIRECT — the `t => this.#draw(t)` self-reference rides as the
/// draw_callback PARAMETER (the FnOnce NO-RECURSION quirk — the host
/// supplies the continuation; probe D8); the returned rAF handle is
/// DISCARDED (the JS discards it — the #rafId write is the host wiring
/// inside #requestDraw). 15 arguments → #[allow(too_many_arguments)]
/// (the B256/B258 precedent — the new maximum for the batch).
#[allow(clippy::too_many_arguments)]
pub fn draw(
    gl: u64,
    program: u64,
    animation_start_time: f64,
    time: f64,
    duration: f64,
    particles_count: u32,
    use_program: impl FnOnce(u64, u64),
    clear: impl FnOnce(u64),
    set_animation_start_time: impl FnOnce(f64),
    reset_for_next_run: impl FnOnce(),
    get_uniform_location: impl FnOnce(&str) -> UniformLocation,
    uniform_1f: impl FnOnce(UniformLocation, f64),
    draw_arrays: impl FnOnce(u64, u32, u32),
    draw_callback: impl FnOnce(f64) + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce(f64) + 'static>) -> u64,
) {
    // JS: const gl = this.#webglContext; gl.useProgram(this.#program); —
    // the field reads ride as parameters; useProgram FIRST (probe D1).
    use_program(gl, program);
    // JS: if (this.#animationStartTime === -1) { this.#animationStartTime
    //     = time; } — the STRICT === guard (probe D2/D2d); the write leg.
    // JS: const elapsed = time - this.#animationStartTime; — the
    // READ-AFTER-WRITE: the field reads the WRITTEN value → the
    // read-back is the local `time` (probe D2b — the first-frame elapsed
    // is ALWAYS 0).
    let start = if animation_start_time == -1.0 {
        set_animation_start_time(time);
        time
    } else {
        animation_start_time
    };
    // JS: const elapsed = time - this.#animationStartTime; — the f64
    // arithmetic PORT-SIDE (probe D2c/D3).
    let elapsed = time - start;
    // JS: if (elapsed > this.#duration) { this.#resetForNextRun(); return; }
    // — the STRICT > guard (probe D4/D5 boundary: elapsed == duration →
    // continue; probe D10: NaN → continue).
    if elapsed > duration {
        reset_for_next_run();
        return;
    }
    // JS: gl.clear(gl.COLOR_BUFFER_BIT); — the constant ENCAPSULATED by
    // the seam (the compile_shader B254 precedent).
    clear(gl);
    // JS: this.#setUniform1f("u_ElapsedTime", elapsed); — the Q0627 DONE
    // port DIRECT (the same-module call — the two seams forward; the
    // literal VERBATIM, probe D6).
    set_uniform1f("u_ElapsedTime", elapsed, get_uniform_location, uniform_1f);
    // JS: gl.drawArrays(gl.POINTS, 0, this.#particlesCount); — the POINTS
    // mode ENCAPSULATED by the seam (the call-site-fixed constant — the
    // B254 precedent); the numeric literal 0 (first) PORT-SIDE (probe D7).
    draw_arrays(gl, 0, particles_count);
    // JS: this.#requestDraw(); — the Q0636 DONE port DIRECT; the
    // `t => this.#draw(t)` self-reference rides as the draw_callback
    // parameter (the FnOnce no-recursion quirk — the host supplies the
    // continuation); the returned handle is DISCARDED (the JS discards —
    // the #rafId write is the host wiring, probe D8).
    let _ = request_draw(draw_callback, request_animation_frame);
}

// --- B262: the ZapDissolve GL-двойники (Q0644 + Q0645 —
// --- user-confirmed «ZapDissolve GL-двойники»); the twin GL-cleanup
// --- pair of the B258 initialize + B260 canvas+draw family.

/// Clean-room port: `#resetForNextRun()` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:567` (Q0644 — size 28, SYNC):
/// the GL-cleanup twin of `tearDown` (Q0645 — the B258 initialize
/// twin precedent: the IDENTICAL texture/buffer delete+null legs; the
/// DIVERGENCE witnesses — Q0645 adds the program + loseContext legs,
/// Q0644 adds the clear leg; the rAF asymmetry — Q0644 guards BOTH
/// legs on the #rafId truthiness vs Q0645's window-guard + UNCONDITIONAL
/// null-write). The field reads ride as PARAMETERS (Option<u64> — the
/// JS truthiness; the host maps null→None); the host-state writes ride
/// as the SEPARATE seams (the B258 set_dot_pos/set_was_dragging
/// precedent); the gl-constants are ENCAPSULATED (COLOR_BUFFER_BIT
/// inside clear — the B260 draw precedent); `window` rides HOST-SIDE
/// (the cancel seam closes over it — the JS TypeError contract when
/// window is absent is host wiring, documented). The seam CLOSES the
/// B260 draw's reset_for_next_run FnOnce() parameter (the host wires
/// the call — the Q0461 precedent). Pins from probe b262_probe.js
/// R1–R8 (Node v24 host-language reimplementation; NOT original-code
/// runs).
#[allow(clippy::too_many_arguments)]
pub fn reset_for_next_run(
    webgl: Option<u64>,
    texture: Option<u64>,
    buffer: Option<u64>,
    raf_id: Option<u64>,
    on_complete: Option<u64>,
    delete_texture: impl FnOnce(u64, u64),
    set_texture_null: impl FnOnce(),
    delete_buffer: impl FnOnce(u64, u64),
    set_buffer_null: impl FnOnce(),
    clear: impl FnOnce(u64),
    set_has_triggered: impl FnOnce(bool),
    set_animation_start_time: impl FnOnce(f64),
    cancel_animation_frame: impl FnOnce(u64),
    set_raf_id_null: impl FnOnce(),
    call_on_complete: impl FnOnce(),
    set_on_complete_null: impl FnOnce(),
) {
    // JS: const gl = this.#webglContext; if (gl) { ... } — the field
    // read rides as the webgl PARAMETER; the truthiness guard (probe
    // R2: the GL block SKIPS, the tail legs still run).
    if let Some(gl) = webgl {
        // JS: if (this.#texture) { gl.deleteTexture(this.#texture);
        //   this.#texture = null; } — the SEPARATE delete+null legs
        //   (the B258 precedent; probe R3: the two handles guard
        //   INDEPENDENTLY).
        if let Some(tex) = texture {
            delete_texture(gl, tex);
            set_texture_null();
        }
        // JS: if (this.#buffer) { gl.deleteBuffer(this.#buffer);
        //   this.#buffer = null; }
        if let Some(buf) = buffer {
            delete_buffer(gl, buf);
            set_buffer_null();
        }
        // JS: gl.clear(gl.COLOR_BUFFER_BIT); — the constant
        //   ENCAPSULATED by the seam (the B260 draw clear precedent —
        //   probe R7); the twin divergence: Q0645 has NO clear leg.
        clear(gl);
    }
    // JS: this.#hasTriggered = false; — the CONSTANT false through the
    //   write seam (the B258 set_was_dragging(false) precedent —
    //   probe R7).
    set_has_triggered(false);
    // JS: this.#animationStartTime = -1; — the constant -1 through the
    //   SAME-shape seam as draw's set_animation_start_time (the same
    //   host field — the shape consistency — probe R7).
    set_animation_start_time(-1.0);
    // JS: if (this.#rafId) { this.window.cancelAnimationFrame(
    //   this.#rafId); this.#rafId = null; } — the #rafId TRUTHINESS
    //   guard SKIPS BOTH legs (probe R5); window rides HOST-SIDE (the
    //   cancel seam closes over it — the documented TypeError
    //   contract).
    if let Some(id) = raf_id {
        cancel_animation_frame(id);
        set_raf_id_null();
    }
    // JS: if (this.#onComplete) { this.#onComplete();
    //   this.#onComplete = null; } — the PRESENCE-ONLY handle
    //   (truthiness; the call carries no args — probe R6: absent →
    //   BOTH legs skip).
    if on_complete.is_some() {
        call_on_complete();
        set_on_complete_null();
    }
}

/// Clean-room port: `tearDown()` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:599` (Q0645 — size 37, SYNC):
/// the GL-cleanup twin of `reset_for_next_run` (Q0644 — the B258
/// initialize twin precedent). DIVERGENCE witnesses (probe T8): NO
/// clear leg (Q0644 has it); the program delete + getExtension/loseContext
/// legs (Q0644 has neither); the LOOSE `window != null` guard with the
/// #rafId riding AS-IS (null allowed — probe T5) vs Q0644's #rafId
/// truthiness; the UNCONDITIONAL #rafId = null write (probe T4 —
/// Q0644 guards it); the content try/catch with the EMPTY catch
/// (the Q3166 init_specific_engine precedent — the exception travels
/// AS DATA; Err swallowed SILENTLY, the tail legs still run — probe
/// T7); the trailing #content = null (UNCONDITIONAL — probe T6) +
/// #initialized = false writes. FAMILY NOTE: the canonical name
/// `tearDown` is carried by THREE modules — ZenSelectorComponent
/// Q0587, zap_overlay_ops Q0659, and this — the boosts-level
/// re-export stays OFF (the initialize B258 precedent). Pins from
/// probe b262_probe.js T1–T10 (Node v24 host-language
/// reimplementation; NOT original-code runs).
#[allow(clippy::too_many_arguments)]
pub fn tear_down(
    webgl: Option<u64>,
    texture: Option<u64>,
    buffer: Option<u64>,
    program: Option<u64>,
    window: Option<u64>,
    raf_id: Option<u64>,
    content: Option<u64>,
    doc: u64,
    delete_texture: impl FnOnce(u64, u64),
    set_texture_null: impl FnOnce(),
    delete_buffer: impl FnOnce(u64, u64),
    set_buffer_null: impl FnOnce(),
    delete_program: impl FnOnce(u64, u64),
    set_program_null: impl FnOnce(),
    get_extension: impl FnOnce(u64, &str) -> Option<u64>,
    lose_context: impl FnOnce(u64),
    cancel_animation_frame: impl FnOnce(u64, Option<u64>),
    set_raf_id_null: impl FnOnce(),
    remove_anonymous_content: impl FnOnce(u64, u64) -> Result<(), String>,
    set_content_null: impl FnOnce(),
    set_initialized: impl FnOnce(bool),
) {
    // JS: const gl = this.#webglContext; if (gl) { ... } — the field
    // read rides as the webgl PARAMETER; the truthiness guard (probe
    // T2: the GL block SKIPS, the tail legs still run).
    if let Some(gl) = webgl {
        // JS: if (this.#texture) { gl.deleteTexture(this.#texture);
        //   this.#texture = null; } — the SEPARATE delete+null legs
        //   (the twin-IDENTICAL block — probe T1).
        if let Some(tex) = texture {
            delete_texture(gl, tex);
            set_texture_null();
        }
        // JS: if (this.#buffer) { gl.deleteBuffer(this.#buffer);
        //   this.#buffer = null; }
        if let Some(buf) = buffer {
            delete_buffer(gl, buf);
            set_buffer_null();
        }
        // JS: if (this.#program) { gl.deleteProgram(this.#program);
        //   this.#program = null; } — the TWIN DIVERGENCE: Q0645
        //   deletes the PROGRAM (Q0644 does not — probe T8).
        if let Some(prog) = program {
            delete_program(gl, prog);
            set_program_null();
        }
        // JS: const loseCtx = gl.getExtension("WEBGL_lose_context");
        //   loseCtx?.loseContext(); — the literal VERBATIM PORT-SIDE
        //   (the set_uniform1f B260 literal precedent — probe T9); the
        //   ?. optional chain = the Some-guard (probe T3: None →
        //   loseContext SKIPS, the block CONTINUES).
        if let Some(lose_ctx) = get_extension(gl, "WEBGL_lose_context") {
            lose_context(lose_ctx);
        }
    }
    // JS: if (this.window != null) { this.window.cancelAnimationFrame(
    //   this.#rafId); } — the LOOSE != null guard (None covers null +
    //   undefined — probe T4); the #rafId rides AS-IS (null allowed —
    //   probe T5); the window handle rides as the PARAMETER (the
    //   T-vs-R asymmetry — Q0644 closes window HOST-SIDE).
    if let Some(win) = window {
        cancel_animation_frame(win, raf_id);
    }
    // JS: this.#rafId = null; — the UNCONDITIONAL null-write (the
    //   Q0644 asymmetry witness — probe T4: runs even when window is
    //   null).
    set_raf_id_null();
    // JS: if (this.#content) { try { this.document.removeAnonymousContent(
    //   this.#content); } catch { /* This might fail but that's not an
    //   issue */ } } — the EMPTY catch SILENT (the Q3166
    //   init_specific_engine precedent — the exception travels AS
    //   DATA; Err swallowed, the tail legs still run — probe T7).
    if let Some(cont) = content {
        // The if-let form: the call happens; the Err arm is the
        // silent swallow (the empty catch — probe T7).
        if let Ok(()) = remove_anonymous_content(doc, cont) {}
    }
    // JS: this.#content = null; — UNCONDITIONAL (probe T6: runs even
    //   when content is null).
    set_content_null();
    // JS: this.#initialized = false; — the CONSTANT false through the
    //   write seam (the B258 set_was_dragging(false) precedent).
    set_initialized(false);
}

// --- B271: the ZapDissolve init-elements + program-creation pair
// --- (Q0629 + Q0631 — the AUTONOMOUS strongest-link pick: the DIRECT await
// --- dependency inside the SAME module; head #25 Q0629 CLOSES the §9 seam
// --- «initialize (ZapDissolve)»; the compile_shader Q0632 DONE port feeds
// --- create_program; the await legs ride the B205/B258 host-resolved-seam
// --- convention — B270 kept initialize_dissolve_effect a seam with Q0628
// --- DONE, so the promise is NOT modelled here either).

/// Clean-room port: the element initializer (`#initializeElements()` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:188`, Q0629 — size 25, ASYNC: the
/// port orchestrates SYNCHRONOUSLY, the B205/B258 precedent — the await leg
/// `await this.#createProgram(...)` rides the host-resolved seam):
/// `const canvas = this.getElementById("zen-zap-dissolve-canvas"); const gl
/// = canvas.getContext("webgl", { alpha: true, antialias: true,
/// premultipliedAlpha: false }); this.#webglContext = gl; if (!gl) {
/// console.error("WebGL is not supported."); return; }
/// this.#resizeCanvasToClientSize(canvas); gl.enable(gl.BLEND);
/// gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.clearColor(0, 0, 0,
/// 0); gl.viewport(0, 0, canvas.width, canvas.height); this.#program = await
/// this.#createProgram(gl, this.VERT, this.FRAG);` — the id leg rides the
/// Q0641 DONE get_element_by_id port DIRECT (the same-module call — the
/// B259/B260 precedent); the null element THROWS in JS (the expect documents
/// the TypeError contract — the G10 precedent); the options object rides as
/// the Vec-PAIRS carrier (the assign_style/send_zap_bar_update precedent) —
/// keys «alpha»/«antialias»/«premultipliedAlpha» + values VERBATIM in source
/// order (probe I4); the «webgl» + «zen-zap-dissolve-canvas» literals
/// VERBATIM PORT-SIDE (probe I4/I5); the #webglContext write rides BEFORE
/// the guard — the null result is WRITTEN TOO (probe I2 — the write seam
/// takes Option<u64>); the guard error message «WebGL is not supported.»
/// VERBATIM (probe I3); the resize leg rides the Q0630 DONE
/// resize_canvas_to_client_size port DIRECT (the same-module call — the
/// B259 precedent) — the #webglContext read-back reuses the WRITTEN local
/// (the G8 precedent — the guard proved truthy, Some rides); the innerWidth/
/// innerHeight + the canvas dimension reads ride as PARAMETERS (the host
/// extracts — the B258 convention); the THREE GL-config legs with the
/// constants ENCAPSULATED by the seams (the compile_shader B254/draw B260
/// precedent — BLEND inside enable, SRC_ALPHA+ONE_MINUS_SRC_ALPHA inside
/// blendFunc); the clearColor 0,0,0,0 literals PORT-SIDE (probe I7); the
/// viewport leg reads canvas.width/height AFTER the resize — the two reads
/// ride the CLOSURE seams (probe I6: an eager pre-read would be STALE on the
/// mismatch path — the resize may have written the inner dimensions); the
/// viewport seam serves BOTH legs (the resize forward + the direct leg) —
/// the wrapper closure captures the FnMut seam by reference (the E0382
/// lesson — the B256/B257 precedent; the wrapper is the borrow-checker
/// artifact, NOT a JS witness); the createProgram leg is the AWAIT — the
/// B205/B258/B270 host-resolved seam (the promise is NOT modelled; the
/// port's seam is the synchronous call); the #program write is
/// UNCONDITIONAL — the null result rides (probe I8 — the write seam takes
/// Option<u64>); the VERT/FRAG field reads ride as &str PARAMETERS (the
/// host extracts — the B258 convention). This port CLOSES the §9 seam
/// «initialize (ZapDissolve)» (the §9 row Q0629). Probe pins
/// (/tmp/opencode/b271_probe.js I1–I10; Node v24 host-language
/// reimplementation; NOT original-code runs): I1 the happy-path leg order;
/// I2 the write-before-guard null path; I3 the error message; I4 the
/// options literal; I5 the id literal; I6 the post-resize viewport reads;
/// I7 the clearColor literals; I8 the unconditional program write; I9 purity
/// ×1000; I10 the missing-canvas THROW contract.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::redundant_closure)]
pub fn initialize_elements(
    inner_width: u64,
    inner_height: u64,
    canvas_width: u64,
    canvas_height: u64,
    vert: &str,
    frag: &str,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    get_context_webgl: impl FnOnce(u64, &str, Vec<(&str, bool)>) -> Option<u64>,
    set_webgl_context: impl FnOnce(Option<u64>),
    console_error: impl FnOnce(&str),
    set_width: impl FnOnce(u64, u64),
    set_height: impl FnOnce(u64, u64),
    mut viewport: impl FnMut(u64, u64, u64, u64, u64),
    enable_blend: impl FnOnce(u64),
    blend_func: impl FnOnce(u64),
    clear_color: impl FnOnce(u64, u64, u64, u64, u64),
    canvas_width_read: impl FnOnce(u64) -> u64,
    canvas_height_read: impl FnOnce(u64) -> u64,
    create_program: impl FnOnce(u64, &str, &str) -> Option<u64>,
    set_program: impl FnOnce(Option<u64>),
) {
    // JS: const canvas = this.getElementById("zen-zap-dissolve-canvas");
    // — the Q0641 DONE port DIRECT (the same-module call — the B259
    // precedent); the null element THROWS in JS (the expect documents the
    // TypeError contract — probe I10/the G10 precedent).
    let canvas = get_element_by_id("zen-zap-dissolve-canvas", root_get_element_by_id)
        .expect("initialize_elements: the canvas element must exist — the JS THROWS TypeError on null.getContext");
    // JS: const gl = canvas.getContext("webgl", { alpha: true, antialias:
    //     true, premultipliedAlpha: false }); — the options literal VERBATIM
    // in source order (probe I4 — the Vec-pairs carrier).
    let gl = get_context_webgl(
        canvas,
        "webgl",
        vec![
            ("alpha", true),
            ("antialias", true),
            ("premultipliedAlpha", false),
        ],
    );
    // JS: this.#webglContext = gl; — the write BEFORE the guard; the null
    // result rides TOO (probe I2).
    set_webgl_context(gl);
    // JS: if (!gl) { console.error("WebGL is not supported."); return; }
    // — the guard; the message VERBATIM (probe I3); the EARLY return skips
    // every remaining leg (probe I2/I2b — #program NOT written).
    if gl.is_none() {
        console_error("WebGL is not supported.");
        return;
    }
    // The guard above proved Some — the handle is infallible here.
    let gl =
        gl.expect("initialize_elements: the guard above returned on None — the handle is Some");
    // JS: this.#resizeCanvasToClientSize(canvas); — the Q0630 DONE port
    // DIRECT (the same-module call — the B259 precedent); the
    // #webglContext read-back reuses the WRITTEN local (the G8 precedent —
    // Some(gl): the guard proved truthy); the viewport leg forwards via the
    // WRAPPER (the E0382 lesson — the seam serves BOTH resize and the
    // direct leg below; the wrapper is the borrow-checker artifact — the
    // B256/B257 precedent).
    resize_canvas_to_client_size(
        canvas,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        Some(gl),
        set_width,
        set_height,
        |g, x, y, w, h| viewport(g, x, y, w, h),
    );
    // JS: gl.enable(gl.BLEND); — the constant ENCAPSULATED by the seam (the
    // B254/B260 precedent).
    enable_blend(gl);
    // JS: gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); — both
    // constants ENCAPSULATED (probe I1 order).
    blend_func(gl);
    // JS: gl.clearColor(0, 0, 0, 0); — the literals PORT-SIDE (probe I7).
    clear_color(gl, 0, 0, 0, 0);
    // JS: gl.viewport(0, 0, canvas.width, canvas.height); — the 0,0 literals
    // PORT-SIDE; the dimension reads ride the CLOSURE seams — AFTER the
    // resize (probe I6: an eager pre-read would be STALE on the mismatch
    // path — the resize may have written the inner dimensions).
    viewport(
        gl,
        0,
        0,
        canvas_width_read(canvas),
        canvas_height_read(canvas),
    );
    // JS: this.#program = await this.#createProgram(gl, this.VERT,
    //     this.FRAG); — the AWAIT leg host-resolved (the B205/B258/B270
    // convention — the promise is NOT modelled); the write UNCONDITIONAL —
    // the null result rides TOO (probe I8).
    set_program(create_program(gl, vert, frag));
}

/// Clean-room port: the program creator (`#createProgram(gl, vertContent,
/// fragContent)` — `src/zen/boosts/ZenZapDissolve.sys.mjs:242`, Q0631 —
/// size 34, ASYNC WITH NO await INSIDE — the PURE async marker (probe P8:
/// the leg sequence is IDENTICAL to sync; the port is a plain fn — the
/// B205/B258 convention): `const vertexShader = this.#compileShader(gl,
/// vertContent, gl.VERTEX_SHADER); const fragmentShader =
/// this.#compileShader(gl, fragContent, gl.FRAGMENT_SHADER); if
/// (!vertexShader || !fragmentShader) { console.error("Program creation
/// aborted: One or more shaders failed to compile."); return null; } const
/// program = gl.createProgram(); gl.attachShader(program, vertexShader);
/// gl.attachShader(program, fragmentShader); gl.linkProgram(program);
/// gl.detachShader(program, vertexShader); gl.detachShader(program,
/// fragmentShader); gl.deleteShader(vertexShader); gl.deleteShader
/// (fragmentShader); if (!gl.getProgramParameter(program, gl.LINK_STATUS))
/// { console.error("Shader program initializiation failure:",
/// gl.getProgramInfoLog(program)); } return program;` — the TWO compileShader
/// legs ride the Q0632 DONE compile_shader port DIRECT (the same-module
/// call — the B259 precedent); the DOUBLE forward of the SHARED seams rides
/// the wrapper closures capturing the FnMut seams by reference — the
/// sequential borrows (the E0382 lesson — the B256/B257 precedent; the
/// wrappers are the borrow-checker artifact, NOT a JS witness); the
/// VERTEX_SHADER/FRAGMENT_SHADER type constants ride as PARAMETERS (the
/// host extracts — compile_shader takes the type as u32); the abort guard
/// is the ||-DISJUNCTION over the two Option results (probe P2/P10 — F-only
/// failure STILL aborts); the abort message «Program creation aborted: One
/// or more shaders failed to compile.» VERBATIM (probe P2); the LEAK
/// QUIRK (probe P3/P3b — FINDINGS, NOT fixed): on the abort path the
/// SUCCESSFUL shader is NEVER deleted (compile_shader deleted the FAILED
/// one internally — the early return precedes the delete legs); the
/// «initializiation» TYPO is VERBATIM PORT-SIDE (probe P4 — the witness
/// string carries it; NOT corrected); the LINK-FAILURE quirk (probe P5 —
/// FINDINGS, NOT fixed): the status failure logs but STILL RETURNS the
/// program (no early return — the JS `return program;` is UNCONDITIONAL);
/// the info log READS BEFORE the error call (the argument evaluation order
/// — the S2/S3 compile_shader precedent — probe P6); the detach×2 +
/// delete×2 legs run AFTER linkProgram and BEFORE the status check (probe
/// P7); the LINK_STATUS constant is ENCAPSULATED by the get_link_status
/// seam (the COMPILE_STATUS precedent); the «Shader compilation failure:»
/// message rides compile_shader's OWN console_error seam (the 2-arg shape —
/// SHARED with the link-failure leg — one seam serves both 2-arg calls);
/// the abort message rides the SEPARATE 1-arg console_error_msg seam (the
/// JS arity is preserved — NOT fabricated); the Shader handles are Copy —
/// reused across the attach/detach/delete legs (no move — the E0382-adjacent
/// discipline); the return is Option<u64> (the JS `return null` → None —
/// the written-state shape — the seam provides the program handle). Probe
/// pins (/tmp/opencode/b271_probe.js P1–P10; Node v24 host-language
/// reimplementation; NOT original-code runs): P1 the happy-path leg order;
/// P2 the abort message + null; P3 the leak quirk (V/F-fail mirrors); P3c
/// both-fail (2 internal deletes); P4 the typo VERBATIM; P5 link-fail
/// still returns; P6 log-before-error; P7 detach/delete-before-status; P8
/// the pure-async witness; P9 purity ×1000; P10 the ||-guard.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::redundant_closure)]
pub fn create_program(
    vert_content: &str,
    frag_content: &str,
    vertex_shader_type: u32,
    fragment_shader_type: u32,
    mut create_shader: impl FnMut(u32) -> Shader,
    mut shader_source: impl FnMut(Shader, &str),
    mut compile: impl FnMut(Shader),
    mut get_compile_status: impl FnMut(Shader) -> bool,
    mut get_shader_info_log: impl FnMut(Shader) -> String,
    mut delete_shader: impl FnMut(Shader),
    mut console_error: impl FnMut(&str, &str),
    console_error_msg: impl FnOnce(&str),
    create_program_fn: impl FnOnce() -> u64,
    mut attach_shader: impl FnMut(u64, Shader),
    link_program: impl FnOnce(u64),
    mut detach_shader: impl FnMut(u64, Shader),
    get_link_status: impl FnOnce(u64) -> bool,
    get_program_info_log: impl FnOnce(u64) -> String,
) -> Option<u64> {
    // JS: const vertexShader = this.#compileShader(gl, vertContent,
    //     gl.VERTEX_SHADER); — the Q0632 DONE port DIRECT (the same-module
    // call — the B259 precedent); the DOUBLE forward rides the WRAPPER
    // closures (the E0382 lesson — the B256/B257 precedent; the wrappers
    // are the borrow-checker artifact — the sequential borrows end when
    // each compile_shader call returns).
    let vertex_shader = compile_shader(
        vert_content,
        vertex_shader_type,
        |t| create_shader(t),
        |s, src| shader_source(s, src),
        |s| compile(s),
        |s| get_compile_status(s),
        |s| get_shader_info_log(s),
        |s| delete_shader(s),
        |m, l| console_error(m, l),
    );
    // JS: const fragmentShader = this.#compileShader(gl, fragContent,
    //     gl.FRAGMENT_SHADER); — the SECOND compileShader leg (the shared
    // seams — the second wrapper set; probe P1 order: V compiles FIRST).
    let fragment_shader = compile_shader(
        frag_content,
        fragment_shader_type,
        |t| create_shader(t),
        |s, src| shader_source(s, src),
        |s| compile(s),
        |s| get_compile_status(s),
        |s| get_shader_info_log(s),
        |s| delete_shader(s),
        |m, l| console_error(m, l),
    );
    // JS: if (!vertexShader || !fragmentShader) { ... return null; } — the
    // ||-DISJUNCTION guard (probe P2/P10 — F-only failure STILL aborts).
    if vertex_shader.is_none() || fragment_shader.is_none() {
        // JS: console.error("Program creation aborted: One or more shaders
        //     failed to compile."); — the message VERBATIM (probe P2); the
        // LEAK QUIRK (probe P3 — FINDINGS, NOT fixed): the successful
        // shader is NEVER deleted on this path.
        console_error_msg("Program creation aborted: One or more shaders failed to compile.");
        // JS: return null;
        return None;
    }
    // The guard above proved Some — the handles are infallible here.
    let vertex_shader = vertex_shader
        .expect("create_program: the guard above returned on None — the handle is Some");
    let fragment_shader = fragment_shader
        .expect("create_program: the guard above returned on None — the handle is Some");
    // JS: const program = gl.createProgram();
    let program = create_program_fn();
    // JS: gl.attachShader(program, vertexShader); gl.attachShader(program,
    //     fragmentShader); — the attach legs in source order (probe P1).
    attach_shader(program, vertex_shader);
    attach_shader(program, fragment_shader);
    // JS: gl.linkProgram(program);
    link_program(program);
    // JS: gl.detachShader(program, vertexShader); gl.detachShader(program,
    //     fragmentShader); — AFTER link, BEFORE the status check (probe P7).
    detach_shader(program, vertex_shader);
    detach_shader(program, fragment_shader);
    // JS: gl.deleteShader(vertexShader); gl.deleteShader(fragmentShader);
    // — the post-link deletes (probe P7; the Shader handles are Copy — the
    // reuse across the legs).
    delete_shader(vertex_shader);
    delete_shader(fragment_shader);
    // JS: if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    //     console.error("Shader program initializiation failure:",
    //     gl.getProgramInfoLog(program)); } — the LINK_STATUS constant
    // ENCAPSULATED (the COMPILE_STATUS precedent); the TYPO VERBATIM
    // (probe P4 — NOT corrected); the log READS BEFORE the error call (the
    // S2/S3 precedent — probe P6); the LINK-FAILURE QUIRK (probe P5 —
    // FINDINGS, NOT fixed): NO early return — the program rides anyway.
    if !get_link_status(program) {
        let log = get_program_info_log(program);
        console_error("Shader program initializiation failure:", &log);
    }
    // JS: return program; — UNCONDITIONAL (probe P5 — link failure STILL
    // returns; the JS `return null` on the abort path above → None).
    Some(program)
}

// --- B274: the ZapDissolve trigger pair (Q0639 dissolve + Q0635
// --- bindParameters — the lifecycle TRIGGER + the particle-binder;
// --- the shared GL state rides from the B271 initialize_elements).

/// Clean-room port: the dissolve trigger (`dissolve(element,
/// onComplete)` — `src/zen/boosts/ZenZapDissolve.sys.mjs:488`, Q0639 —
/// size 37, SYNC): the ONE-SHOT lifecycle trigger — the guard
/// `!initialized || hasTriggered || !element` → SILENT early return
/// (probe D2/D3/D4 — zero legs); the #hasTriggered LATCH is written
/// BEFORE the zero-size check — the zero-size SKIP path latches TOO
/// (quirk — probe D5/D6/D7: a second dissolve NEVER fires); the
/// #onComplete callback rides HOST-SIDE (the B252/B255 capture
/// pattern); the zero-size guard: rect.width === 0 || rect.height ===
/// 0 → console.warn VERBATIM «[ZapDissolve]: element has zero size.
/// Skipping dissolve» + return (probe D5/D6); the capture canvas is
/// created («canvas» VERBATIM) + sized + the «2d» context literal
/// VERBATIM; the dissolve-canvas id VERBATIM «zen-zap-dissolve-canvas»
/// (the Q0641 DONE port DIRECT — the same-module call — the B259/B271
/// precedent; the null element THROWS — the expect documents the
/// TypeError contract — the G10 precedent); the Q0630 resize DIRECT
/// forward — set_width/set_height serve TWICE (the capture writes +
/// the forward — the SAME canvas.width/height setter in JS): the seams
/// carry f64 (rect.width/height are floats — the HOST coerces the DOM
/// setter; NO port-side coercion invented — a NEGATIVE dimension
/// passes the STRICT === 0 guard and rides to the host — quirk, not
/// fixed); the resize u64 seams ride WIDENING wrappers (u64→f64 exact
/// in the domain); the viewport seam single-use → moved); the
/// drawWindow SUMS port-side (rect.left +
/// scrollX / rect.top + scrollY — probe D1) + the bg literal VERBATIM
/// «rgba(0,0,0,0)» (the window handle ENCAPSULIZED by the seam — the
/// B241 chain precedent); loadTexture (the Q0634 NS seam) +
/// bindParameters (the Q0635 NS→REAL witness — the D6 form) AFTER the
/// draw; #animationStartTime = -1 port-side; the Q0636 requestDraw
/// DIRECT (the draw precedent :642 — the `t => this.#draw(t)`
/// self-reference rides draw_callback; the handle DISCARDED — the JS
/// discards too — the #rafId write is host wiring). Probe b274_probe.js
/// D1–D10.
#[allow(clippy::too_many_arguments)]
pub fn dissolve(
    element: Option<u64>,
    initialized: bool,
    has_triggered: bool,
    inner_width: u64,
    inner_height: u64,
    canvas_width: u64,
    canvas_height: u64,
    webgl_context: Option<u64>,
    scroll_x: f64,
    scroll_y: f64,
    element_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    console_warn: impl FnOnce(&str),
    create_element: impl FnOnce(&str) -> u64,
    mut set_width: impl FnMut(u64, f64),
    mut set_height: impl FnMut(u64, f64),
    get_context_2d: impl FnOnce(u64) -> u64,
    root_get_element_by_id: impl FnOnce(&str) -> Option<u64>,
    draw_window: impl FnOnce(u64, f64, f64, f64, f64, &str),
    load_texture: impl FnOnce(u64),
    bind_parameters: impl FnOnce(u64),
    set_has_triggered: impl FnOnce(),
    set_on_complete: impl FnOnce(),
    viewport: impl FnOnce(u64, u64, u64, u64, u64),
    set_animation_start_time: impl FnOnce(f64),
    draw_callback: impl FnOnce(f64) + 'static,
    request_animation_frame: impl FnOnce(Box<dyn FnOnce(f64) + 'static>) -> u64,
) {
    // JS: if (!this.#initialized || this.#hasTriggered || !element) {
    //     return; } — the SILENT guard (probe D2/D3/D4 — zero legs).
    if !initialized || has_triggered || element.is_none() {
        return;
    }
    // The guard above proved Some — the handle is infallible here.
    let element =
        element.expect("dissolve: the guard above returned on None — the element is Some");
    // JS: this.#hasTriggered = true; — the LATCH BEFORE the zero-check
    //     (quirk: the zero-size SKIP path latches TOO — probe D5/D7: a
    //     second dissolve NEVER fires).
    set_has_triggered();
    // JS: this.#onComplete = onComplete; — the callback rides HOST-SIDE
    //     (the B252/B255 capture pattern).
    set_on_complete();
    // JS: const rect = element.getBoundingClientRect(); — the DOMRect
    //     4-tuple (left, top, width, height — the convention).
    let (rect_left, rect_top, rect_width, rect_height) = element_rect(element);
    // JS: if (rect.width === 0 || rect.height === 0) { console.warn
    //     ("[ZapDissolve]: element has zero size. Skipping dissolve");
    //     return; } — the message VERBATIM (probe D5/D6).
    if rect_width == 0.0 || rect_height == 0.0 {
        console_warn("[ZapDissolve]: element has zero size. Skipping dissolve");
        return;
    }
    // JS: const captureCanvas = this.document.createElement("canvas"); —
    //     the tag literal VERBATIM.
    let capture_canvas = create_element("canvas");
    // JS: captureCanvas.width = rect.width; captureCanvas.height = rect.height;
    // — the f64 seam carries the RAW rect values (the HOST coerces the
    // DOM setter — no port-side coercion; a negative dimension passes
    // the strict === 0 guard above — the doc quirk).
    set_width(capture_canvas, rect_width);
    set_height(capture_canvas, rect_height);
    // JS: const ctx = captureCanvas.getContext("2d"); — the literal VERBATIM.
    let ctx = get_context_2d(capture_canvas);
    // JS: const canvas = this.getElementById("zen-zap-dissolve-canvas"); —
    //     the Q0641 DONE port DIRECT (the same-module call — the B259/
    //     B271 precedent); the id VERBATIM; the null THROWS — the expect
    //     documents the TypeError contract (the G10 precedent).
    let canvas = get_element_by_id("zen-zap-dissolve-canvas", root_get_element_by_id)
        .expect("dissolve: the canvas element must exist — the JS THROWS TypeError on null.width in the resize");
    // JS: this.#resizeCanvasToClientSize(canvas); — the Q0630 DONE port
    //     DIRECT (the B259 precedent). set_width/set_height serve TWICE
    //     (the capture writes above + this forward — the SAME
    //     canvas.width/height setter in JS); the resize port's seams are
    //     u64-typed → the WIDENING wrappers below (u64→f64 exact in the
    //     domain — innerWidth/innerHeight are integers); call-then-MOVE
    //     (the direct borrows end with each call; the wrappers capture
    //     the FnMut seams LAST). The viewport seam single-use → moved.
    resize_canvas_to_client_size(
        canvas,
        inner_width,
        inner_height,
        canvas_width,
        canvas_height,
        webgl_context,
        move |c: u64, w: u64| set_width(c, w as f64),
        move |c: u64, h: u64| set_height(c, h as f64),
        viewport,
    );
    // JS: ctx.drawWindow(this.window, rect.left + this.window.scrollX,
    //     rect.top + this.window.scrollY, rect.width, rect.height,
    //     "rgba(0,0,0,0)"); — the SUMS port-side (probe D1); the bg
    //     literal VERBATIM; the window handle ENCAPSULIZED by the seam
    //     (the B241 chain precedent).
    draw_window(
        ctx,
        rect_left + scroll_x,
        rect_top + scroll_y,
        rect_width,
        rect_height,
        "rgba(0,0,0,0)",
    );
    // JS: this.#loadTexture(captureCanvas); — the Q0634 NS seam (the
    //     host resolves; the capture-canvas handle flows).
    load_texture(capture_canvas);
    // JS: this.#bindParameters(element); — the Q0635 NS→REAL seam (the
    //     same-batch witness — the D6 form; the CHAIN-WITNESS test wires
    //     the REAL bind_parameters).
    bind_parameters(element);
    // JS: this.#animationStartTime = -1; — the literal PORT-SIDE.
    set_animation_start_time(-1.0);
    // JS: this.#requestDraw(); — the Q0636 DONE port DIRECT (the draw
    //     precedent :642 — the self-reference rides draw_callback; the
    //     handle DISCARDED — the JS discards too — the #rafId write is
    //     host wiring).
    let _ = request_draw(draw_callback, request_animation_frame);
}

/// Clean-room port: the particle-binder (`#bindParameters(element)` —
/// `src/zen/boosts/ZenZapDissolve.sys.mjs:394`, Q0635 — size 43, SYNC):
/// the particle-grid computation (cols/rows = floor(dimensions /
/// particleSize=1) — the constant PORT-SIDE — probe B3: 3.7→3, 2.2→2;
/// particlesCount = cols*rows — the write RETURNED — the
/// on_toggle_disable written-pair convention); useProgram; the EIGHT
/// setUniform1f DIRECT calls (the Q0637 DONE same-module — the B259
/// precedent) with the names VERBATIM in source order (probe B1:
/// u_AnimationDuration←duration, u_ParticleSize←1, u_ViewportWidth
/// ←innerWidth, u_ViewportHeight←innerHeight, u_TextureWidth
/// ←rect.width, u_TextureHeight←rect.height, u_TextureLeft←rect.left,
/// u_TextureTop←rect.top) — the two uniform seams DOUBLE-FORWARDED ×8
/// → FnMut + `&mut` reborrow (the E0382 lesson — the sequential
/// borrows end with each call); the indices = the SEQUENTIAL integers
/// 0..particlesCount PORT-SIDE (the Float32Array carrier → Vec<f64> —
/// the host converts); the CONDITIONAL deleteBuffer (the existing
/// #buffer — probe B2: None → no leg); createBuffer + bindBuffer
/// (ARRAY_BUFFER ENCAPSULIZED) + bufferData (ARRAY_BUFFER + STATIC_DRAW
/// ENCAPSULIZED — probe B1b); getAttribLocation «a_ParticleIndex»
/// VERBATIM + enableVertexAttribArray + vertexAttribPointer (FLOAT
/// ENCAPSULIZED; the 1/false/0/0 literals PORT-SIDE — the clear_color
/// precedent); the #buffer write RETURNED (the pair). The rect is its
/// OWN read (the SECOND rect read — dissolve read one too; the element
/// may move between the reads — the ports NEVER share a rect). Probe
/// b274_probe.js B1–B5.
#[allow(clippy::too_many_arguments)]
pub fn bind_parameters(
    element: u64,
    gl: u64,
    duration: f64,
    inner_width: f64,
    inner_height: f64,
    program: u64,
    existing_buffer: Option<u64>,
    element_rect: impl FnOnce(u64) -> (f64, f64, f64, f64),
    use_program: impl FnOnce(u64, u64),
    mut get_uniform_location: impl FnMut(&str) -> UniformLocation,
    mut uniform_1f: impl FnMut(UniformLocation, f64),
    delete_buffer: impl FnOnce(u64, u64),
    create_buffer: impl FnOnce(u64) -> u64,
    bind_array_buffer: impl FnOnce(u64, u64),
    buffer_data: impl FnOnce(u64, &[f64]),
    get_attrib_location: impl FnOnce(u64, u64, &str) -> i32,
    enable_vertex_attrib_array: impl FnOnce(u64, i32),
    vertex_attrib_pointer: impl FnOnce(u64, i32, i32, bool, u64, u64),
) -> (u64, u64) {
    // JS: const rect = element.getBoundingClientRect(); — its OWN read
    //     (the DOMRect 4-tuple convention — probe B1d: the FIRST leg).
    let (rect_left, rect_top, rect_width, rect_height) = element_rect(element);
    // JS: const particleSize = 1; — the constant PORT-SIDE.
    let particle_size = 1.0;
    // JS: const textureWidth = rect.width; const textureHeight = rect.height;
    let texture_width = rect_width;
    let texture_height = rect_height;
    // JS: const cols = Math.floor(textureWidth / particleSize);
    //     const rows = Math.floor(textureHeight / particleSize); — the
    //     floor PORT-SIDE (probe B3).
    let cols = (rect_width / particle_size).floor();
    let rows = (rect_height / particle_size).floor();
    // JS: this.#particlesCount = cols * rows; — the write RETURNED (the
    //     on_toggle_disable convention). The floor results are
    //     integer-valued floats — the cast is exact in the domain.
    let particles_count = cols * rows;
    // JS: gl.useProgram(this.#program);
    use_program(gl, program);
    // JS: this.#setUniform1f(name, value); ×8 — the Q0637 DONE port
    //     DIRECT (the same-module — the B259 precedent); the names
    //     VERBATIM in source order (probe B1); the two uniform seams
    //     DOUBLE-FORWARDED ×8 → FnMut + `&mut` reborrow (the E0382
    //     lesson — sequential borrows end with each call).
    set_uniform1f(
        "u_AnimationDuration",
        duration,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_ParticleSize",
        particle_size,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_ViewportWidth",
        inner_width,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_ViewportHeight",
        inner_height,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_TextureWidth",
        texture_width,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_TextureHeight",
        texture_height,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_TextureLeft",
        rect_left,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    set_uniform1f(
        "u_TextureTop",
        rect_top,
        &mut get_uniform_location,
        &mut uniform_1f,
    );
    // JS: const indices = new Float32Array(this.#particlesCount);
    //     for (let i = 0; i < this.#particlesCount; i++) { indices[i] = i; } —
    //     the SEQUENTIAL integers PORT-SIDE (the Float32Array carrier →
    //     Vec<f64> — the host converts; probe B1b/B4).
    let indices: Vec<f64> = (0..particles_count as usize).map(|i| i as f64).collect();
    // JS: if (this.#buffer) { gl.deleteBuffer(this.#buffer); } — the
    //     CONDITIONAL delete (probe B2: None → no leg).
    if let Some(buffer) = existing_buffer {
        delete_buffer(gl, buffer);
    }
    // JS: const buffer = gl.createBuffer();
    let buffer = create_buffer(gl);
    // JS: gl.bindBuffer(gl.ARRAY_BUFFER, buffer); — ARRAY_BUFFER
    //     ENCAPSULIZED by the seam (the B254/B260/B271 precedent).
    bind_array_buffer(gl, buffer);
    // JS: gl.bufferData(gl.ARRAY_BUFFER, indices, gl.STATIC_DRAW); — both
    //     constants ENCAPSULIZED; the indices ride.
    buffer_data(gl, &indices);
    // JS: const aLoc = gl.getAttribLocation(this.#program,
    //     "a_ParticleIndex"); — the attribute name VERBATIM.
    let a_loc = get_attrib_location(gl, program, "a_ParticleIndex");
    // JS: gl.enableVertexAttribArray(aLoc);
    enable_vertex_attrib_array(gl, a_loc);
    // JS: gl.vertexAttribPointer(aLoc, 1, gl.FLOAT, false, 0, 0); — FLOAT
    //     ENCAPSULIZED; the 1/false/0/0 literals PORT-SIDE (the
    //     clear_color precedent — probe B1b).
    vertex_attrib_pointer(gl, a_loc, 1, false, 0, 0);
    // JS: this.#buffer = buffer; — the write RETURNED (the written pair
    //     — the on_toggle_disable convention).
    (particles_count as u64, buffer)
}
