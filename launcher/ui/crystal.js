// SPDX-License-Identifier: GPL-3.0-or-later
// The crystal S of Suspect behind the launcher's glass. One WebGL canvas holds the whole scene: the S (the geometry
// and the shaders of the website's cover), the beam through its seam, the dust, the blue haze and the flash. No
// library, no module, no worker, nothing evaluated: a classic script that leaves `window.SuspectCrystal`.
//
//   const crystal = SuspectCrystal.mount(element, { pose: 'home', engine: 'native', quality: 'full' });
//   await crystal.intro();                           // black, dust, the flash, the S; crystal.skip() ends it at once
//   crystal.setPose('panel', { duration: 700 });     // or { x, y, scale, depth, yaw, pitch, sway }, whichever of them
//   crystal.setEngine('classic');
//   const start = crystal.play();                    // the S opens as the game gets ready
//   start.setProgress(0.4); start.complete();        // or start.fail(); `start.done` says how it ended
//   crystal.pause(); crystal.resume();               // nothing is drawn in between
//   crystal.setQuality('light');                     // 'full' | 'light' (one still frame) | 'off'
//   crystal.setReducedMotion(true);
//   crystal.destroy();
//
// A pose is given in the pixels of the stage (1585x992, fitted inside the element and centred): `x` and `y` are the
// centre of the S's box, `scale` is the height of the S over the height of the stage, `depth` (0..1) takes it back
// into the haze, `yaw` and `pitch` are its resting angles and `sway` how much of the cover's turning, by itself and
// after the pointer, it keeps (1: all of it). Everything moves on critically damped springs towards what was last
// asked, so a change half way is answered in the same frame.
(() => {
  'use strict';
  const HERE = document.currentScript ? document.currentScript.src : location.href;
  const STAGE = [1585, 992];
  // The S at rest (yaw -.14, pitch -.055) in the square it is drawn in: its height, and its box's centre from the seam.
  const BOX_H = .8464, BOX_X = -.001, BOX_Y = -.0345;
  const POSES = {
    home: { x: 527.5, y: 481.5, scale: .87, depth: 0, yaw: -.12, pitch: -.045, sway: .5 },     // the S fills x 146..909, y 50..913
    panel: { x: 410, y: 484, scale: .84, depth: .55, yaw: -.12, pitch: -.045, sway: .35 },    // to the left and back, half under the wide panel
    center: { x: 791.9, y: 475.8, scale: .5, depth: 0, yaw: -.12, pitch: -.045, sway: .5 },    // the seam in the middle of the stage
    cover: { x: 791.9, y: 426.5, scale: .4909, depth: 0, yaw: -.14, pitch: -.055, sway: 1 }   // the website's cover, to the number
  };

  const X = 0, Y = 1, SCALE = 2, DEPTH = 3, YAW = 4, PITCH = 5, SWAY = 6, POSE = 7, OPEN = 7, ZOOM = 8, SPIN = 9, SHOW = 10,
    BEAM = 11, DUST = 12, BIRTH = 13, FOG = 14, PULSE = 15, ENGINE = 16, MX = 17, MY = 18, COUNT = 19;
  const FIELDS = ['x', 'y', 'scale', 'depth', 'yaw', 'pitch', 'sway'];
  // The intro: seconds, what, where to, how fast (the spring's frequency). PULSE is the flash and X the way home.
  const INTRO = [
    0, DUST, 1, 9,
    .2, BIRTH, 0, 5.5,
    .2, FOG, 1, 3.5,
    .62, BEAM, 1, 12,
    .62, PULSE, 0, 0,
    .74, SHOW, 1, 8,
    .74, SPIN, 0, 5,
    .95, ZOOM, 1, 5,
    1.12, X, 0, 7
  ];
  const INTRO_END = 1.85;

  const clamp = x => Math.max(0, Math.min(1, x));
  const smooth = (x, min, max) => (x = clamp((x - min) / (max - min)), x * x * (3 - 2 * x));

  /** The two ribbons of the S: positions and normals, and the triangles of both faces. */
  function sculpture() {
    const strokes = [
      [
        [450,683,270,615,208,486,231,388,283,179,495,96,745,99,915,98,1058,162,1056,203],
        [847,564,743,513,553,486,568,431,576,386,688,355,815,366,916,371,972,399,996,351]
      ],[
        [877,582,954,605,1083,711,1062,817,1035,950,840,1078,575,1099,381,1126,158,1061,176,1010],
        [475,705,605,752,720,774,706,819,700,860,589,875,468,861,383,852,333,833,286,812]
      ]
    ];
    const cubic = (s, u, n) => {
      const i = Math.min(2, Math.floor(u * 3)), t = u * 3 - i, h = 1 - t, k = i * 6 + n;
      return h * h * h * s[k] + 3 * h * h * t * s[k + 2] + 3 * h * t * t * s[k + 4] + t * t * t * s[k + 6];
    };
    const resolutionU = 176, resolutionV = 56, row = resolutionV + 1;
    const pos = [], index = [], pi = Math.PI;
    const ease = x => .5 - .5 * Math.cos(pi * x);
    for (const [outer, inner] of strokes) {
      for (const sign of [1, -1]) {
        const first = pos.length / 3;
        for (let i = 0; i <= resolutionU; i++) {
          const u = ease(i / resolutionU);
          const ax = cubic(outer, u, 0), ay = cubic(outer, u, 1), bx = cubic(inner, u, 0), by = cubic(inner, u, 1);
          const beam = Math.hypot(ax - bx, ay - by);
          for (let j = 0; j <= resolutionV; j++) {
            const v = ease(j / resolutionV);
            const x = ax + (bx - ax) * v, y = ay + (by - ay) * v;
            const d = 1120 * u * (1 - u), e = beam * v * (1 - v);
            const r = d * e / Math.sqrt(d * d + e * e + .0001);
            // Rounded rim, a recessed facet and a gently cambered polished face.
            const lip = 1 - Math.exp(-r * .127);
            const bead = Math.exp(-((r - 12) * (r - 12)) / 24);
            const cap = Math.sqrt(Math.max(0, lip)) * (48 + 5 * bead + 11 * Math.sin(pi * v) + 3 * Math.sin(5 * u + v * 2));
            const twist = 11 * Math.sin(7 * u + v * 1.6) + 4 * Math.cos(8 * v - 4 * u);
            pos.push((x - 623) / 570, (602 - y) / 570, (sign * cap + twist) / 570);
            if (i && j) {
              const k = first + i * row + j;
              if (sign === 1) index.push(k - row - 1, k - row, k - 1, k - 1, k - row, k);
              else index.push(k - row - 1, k - 1, k - row, k - 1, k, k - row);
            }
          }
        }
      }
    }
    const data = new Float32Array(pos.length * 2);
    for (let i = 0; i < pos.length; i += 3) {
      const u = Math.floor((i / 3) / row) % (resolutionU + 1), v = (i / 3) % row;
      const p = u === 0 ? i : i - row * 3, q = u === resolutionU ? i : i + row * 3;
      const a = v === 0 ? i : i - 3, b = v === resolutionV ? i : i + 3;
      const dx = pos[q] - pos[p], dy = pos[q + 1] - pos[p + 1], dz = pos[q + 2] - pos[p + 2];
      const ex = pos[b] - pos[a], ey = pos[b + 1] - pos[a + 1], ez = pos[b + 2] - pos[a + 2];
      const x = dy * ez - dz * ey, y = dz * ex - dx * ez, z = dx * ey - dy * ex;
      const l = Math.hypot(x, y, z) || 1;
      data.set([pos[i], pos[i + 1], pos[i + 2], x / l, y / l, z / l], 2 * i);
    }
    return [data, new Uint16Array(index)];
  }

  /** The dust: the same 3600 motes as the cover, then both ends of the ones that stretch when the S opens. */
  function dust() {
    let seed = 127;
    const random = () => (seed = (1664525 * seed + 1013904223) >>> 0, seed / 4294967296);
    const randn = () => random() + random() + random() - 1.5;
    const points = [], lines = [];
    for (let i = 0; i < 3600; i++) {
      const x = randn() * .53, stream = i % 3 === 0;
      const y = stream ? randn() * .037 - .105 * Math.sin(x * 5) : randn() * (.56 - .24 * Math.abs(x));
      const z = randn() * .79, ratio = random(), a = random() * 6.28, b = random();
      points.push(x, y, z, ratio, a, b, 0);
      if (Math.fround(ratio) > Math.fround(.6)) lines.push(x, y, z, ratio, a, b, 0, x, y, z, ratio, a, b, 1);
    }
    return [new Float32Array(points.concat(lines)), 3600, lines.length / 7];
  }

  const S_VERTEX = `
    attribute vec3 position, normal;
    uniform mat3 rotation;
    uniform vec2 gate; // Opening fraction, signed travel of the ribbon.
    uniform vec4 view; // The seam and half the square, both in clip space.
    uniform float lens;
    varying vec3 P,N;
    void main() {
      // Hinge both halves at the line cut into the original S. Its slope
      // is 121 / 399.5. Move them along the perpendicular in object space.
      vec3 along=normalize(vec3(399.5,121.,0.));
      vec3 across=vec3(-along.y,along.x,0.);
      float phi=gate.y*.58;
      float c=cos(phi), s=sin(phi);
      vec3 p=position+vec3(0.,.074,0.);
      P=p*c+cross(along,p)*s+along*dot(along,p)*(1.-c);
      N=normal*c+cross(along,normal)*s+along*dot(along,normal)*(1.-c);
      P=rotation*(P+across*(gate.y*1.71))+vec3(0.,0.,.20*gate.x);
      N=rotation*N;
      float w=1.-P.z*lens;
      gl_Position=vec4(P.xy*view.zw+view.xy*w,-.42*P.z,w);
    }
  `;
  const S_FRAGMENT = `
    #ifdef GL_OES_standard_derivatives
    #extension GL_OES_standard_derivatives : enable
    #endif
    precision highp float;
    uniform sampler2D lake;
    uniform float t;
    uniform vec3 tone; // Opacity; 0 for Native, 1 for Classic; how strong the beam is.
    uniform vec2 lamps; // How far the two lamps go after the S as it turns.
    varying vec3 P,N;
    // A light thinner than a pixel, where the glass bends fast, is drawn a pixel wide and as much fainter: left as it
    // is, the pixels that miss it cut the edge of the S into dots.
    #ifdef GL_OES_standard_derivatives
    float step1(float a) { return min(fwidth(a),.5); }
    #else
    float step1(float a) { return 0.; }
    #endif
    float band(float a, float b) { float w=max(b,step1(a)); return exp(-a*a/(w*w))*b/w; }
    vec3 studio(vec3 r) {
      vec3 sky=mix(vec3(.006,.009,.025),vec3(.11,.20,.38),smoothstep(-.40,.86,r.y));
      float key=.64*r.x+.64*r.y+.38*r.z-lamps.x-.03-.08*sin(t*.4)+.02*tone.y;
      float rim=.67*r.x-.52*r.y-.52*r.z-lamps.y+.07*cos(t*.54)-.05*tone.y;
      sky+=vec3(.86,.99,1.22)*(band(key-.55,.023)*2.8+band(key-.48,.16)*.36);
      sky+=vec3(.64,.84,1.25)*band(key-.62,.009);
      sky+=vec3(.75,.87,1.13)*(band(rim+.94,.08)*2.45+band(rim+.83,.021)*1.6);
      sky+=vec3(.46,1.02,1.3)*band(r.z-.14,.035);
      sky+=vec3(.92,.76,1.10)*band(r.y+.65,.04);
      sky+=vec3(.55,.45,.97)*band(r.y+.46,.11);
      sky+=vec3(.92,.97,1.)*band(r.y+.13,.023)*smoothstep(.0,.68,r.x)*1.6;
      sky+=vec3(.38,1.14,1.25)*band(r.x+.46,.081)*smoothstep(.0,.55,r.y);
      return sky;
    }
    void main() {
      vec3 V=normalize(vec3(0.,0.,8.7)-P);
      vec3 n=normalize(N);
      if(dot(n,V)<0.) n=-n;
      float a=clamp(dot(n,V),0.,1.);
      float f=pow(1.-a,3.8);
      vec3 R=reflect(-V,n);
      vec2 uv=vec2(.5,.46)+vec2(P.x,-P.y)*vec2(.172,.264);
      vec2 lens=vec2(n.x,-n.y)*(.24+.08*f);
      vec3 glass=vec3(texture2D(lake,uv-lens*1.11).r,texture2D(lake,uv-lens).g,texture2D(lake,uv-lens*.87).b);
      vec3 caustic=.5+.5*cos(vec3(0.,2.15,4.35)+a*17.+P.x*4.+P.y*2.+t*.42);
      vec3 silver=studio(R);
      vec3 reflected=texture2D(lake,.5+vec2(R.x,-R.y)*.45).rgb;
      float ridge=1.-smoothstep(.72,.99,a);
      vec3 c=glass*vec3(.12,.165,.31)+vec3(.005,.012,.031);
      c+=silver*(.41+.58*ridge+.6*f);
      c+=reflected*vec3(.64,.83,1.)*(.032+.24*f);
      c+=caustic*vec3(.48,.55,.72)*ridge*(.13+.5*max(silver.r,silver.g));
      // Ice-white Fresnel rim and a moving glint from the light at the seam.
      c+=vec3(.82,1.19,1.64)*pow(1.-a,4.)/(1.+3.*step1(a));
      c+=vec3(.17,.40,.73)*band(a-.81,.038)*(.5+.5*sin(P.x*5.-t));
      float glint=max(0.,dot(R,normalize(vec3(.32+.6*sin(t*.45),.52,1.)))), soft=1./(1.+75.*step1(glint));
      c+=vec3(.92,.96,1.)*pow(glint,75.*soft)*soft;
      float seam=abs(dot(P.xy,vec2(-.2899,.957)));
      c+=vec3(.52,.89,1.4)*(tone.z*(.12+ridge)*band(seam,.066));
      c+=vec3(.12,.36,.83)*(tone.z*band(P.y,.075)*(.35+ridge));
      c=1.-exp(-c*1.51);
      c=smoothstep(vec3(.015),vec3(.96),c);
      // Classic: the same glass under a paler, steelier light.
      c=mix(c,vec3(dot(c,vec3(.25,.6,.15)))*vec3(.91,.97,1.06),.2*tone.y);
      gl_FragColor=vec4(c*tone.x,1.);
    }
  `;
  // Everything of the cover that was not the S, screened over it: the haze (a CSS gradient there), the glows of the
  // beam (a 2D canvas there, added up and then screened) and the flash.
  const BACK_VERTEX = `
    attribute vec2 position;
    void main() { gl_Position=vec4(position,0.,1.); }
  `;
  const BACK_FRAGMENT = `
    precision highp float;
    uniform vec2 seam;  // In pixels from the bottom left.
    uniform vec4 beam;  // Its unit in pixels, the unit once grown, its strength, the brightness of its core.
    uniform vec4 haze;  // The radii of the haze in pixels, its opacity, the opacity of the glows.
    uniform vec4 extra; // The travelling glint's offset in pixels, the flash, 0 for Native and 1 for Classic, the room's light.
    // The falloff of the canvas gradient: 1, .68 at .21, .21 at .54, 0 at 1.
    float glow(vec2 d,vec2 r) {
      float q=length(d/r);
      return max(max(1.-1.5238*q,.9791-1.4242*q),max(.4565-.4565*q,0.));
    }
    vec2 lean(vec2 d,vec2 cs) { return vec2(d.x*cs.x+d.y*cs.y,d.y*cs.x-d.x*cs.y); }
    void main() {
      vec2 d=gl_FragCoord.xy-seam;
      float L=beam.x, a=beam.y, e=beam.z;
      float q=length(d/haze.xy);
      vec3 near=mix(vec3(.0745,.1843,.3216),vec3(.094,.157,.318),extra.z);
      vec3 mid=mix(vec3(.0353,.0902,.1529),vec3(.045,.078,.157),extra.z);
      vec3 fog=q<.5?mix(near,mid,q*2.):mix(mid,vec3(.0118,.0275,.0627),min(1.,(q-.5)/.3));
      vec3 c=mix(vec3(.0078,.0118,.0275),fog,(1.-clamp((q-.8)*5.,0.,1.))*haze.z);
      vec3 g=vec3(.161,.4,.773)*(.14*extra.w*glow(lean(d,vec2(.9211,.3894)),vec2(.55,.23)*L));
      g+=vec3(.145,.369,.741)*(.23*e*glow(d,vec2(.97,.135)*a));
      if(abs(d.y)<.05*a) {
        g+=vec3(.184,.4,.867)*(.46*e*glow(d,vec2(.8,.038)*a));
        g+=vec3(.231,.612,1.)*(.83*e*glow(d,vec2(.83*a,max(.5,.005*a))));
        g+=vec3(.78,.914,1.)*(e*glow(d,vec2(.79*a,max(.5,.00126*a))));
        g+=vec3(.933,.976,1.)*(e*glow(d,vec2(.34*a,max(.5,.0028*a))));
        g+=vec3(.467,.824,1.)*(beam.w*e*.61*glow(d,vec2(.15,.047)*a));
        g+=vec3(.992,1.,1.)*(e*glow(d,vec2(.111,.015)*a));
        vec2 k=d-vec2(extra.x,0.);
        g+=vec3(.463,.804,1.)*(e*.68*glow(k,vec2(.054,.018)*L));
        g+=vec3(.957,.98,1.)*(e*glow(k,vec2(.009)*L));
      }
      if(dot(d,d)<.1225*a*a) {
        vec2 m=lean(d,vec2(.9473,.3203));
        g+=vec3(.467,.792,1.)*(e*.55*glow(m,vec2(.34,.033)*a));
        g+=vec3(.863,.961,1.)*(e*.65*glow(m,vec2(.24*a,max(.5,.0065*a))));
        g+=vec3(.714,.902,1.)*(e*.48*glow(lean(d,vec2(.4536,.8912)),vec2(.075*a,max(.5,.008*a))));
      }
      g=min(g*haze.w,1.);
      float u=length(d/(vec2(1.1*(.35+extra.y),.1*(.08+extra.y))*L));
      vec4 p1=vec4(.725,.859,1.,1.), p2=vec4(.0724,.1308,.2053,.267);
      vec4 p=u<.22?mix(vec4(.988,1.,1.,1.),p1,u/.22):u<.57?mix(p1,p2,(u-.22)/.35):p2*max(0.,1.-(u-.57)/.43);
      vec3 o=1.-(1.-c)*(1.-g)*(1.-p.rgb*min(1.,extra.y*.97));
      o+=(fract(sin(dot(gl_FragCoord.xy,vec2(12.9898,78.233)))*43758.5453)-.5)/255.;
      gl_FragColor=vec4(o,1.);
    }
  `;
  const DUST_VERTEX = `
    attribute vec4 mote;  // Across, down, depth, and how large and quick it is.
    attribute vec3 more;  // Its phase, its weight, 1 at the far end of a streak.
    uniform vec4 place;   // The seam in clip space, clip units for one pixel.
    uniform vec4 motion;  // Seconds, the opening, the birth, the field's unit in pixels.
    uniform vec4 turn;    // Cosine and sine of the field's angle, the pointer.
    uniform vec3 look;    // Opacity, how far a streak reaches, 1 while streaks are drawn.
    varying float alpha;
    void main() {
      float z=mote.z, depth=1.44+z-.96*motion.y;
      float ax=mote.x+(turn.z*-.033+.013*sin(motion.x*.16+more.x))*z;
      float ay=mote.y+turn.w*-.032*z+.006*cos(motion.x*.32+more.x);
      vec2 q=vec2(ax*turn.x-ay*turn.y,ax*turn.y+ay*turn.x)*(motion.w*(1.12+motion.z*.54+motion.y*.54)/depth);
      float size=max(1.4,(.85+1.5*mote.w+6.*pow(more.y,10.))*motion.w/750./max(.4,depth));
      alpha=min(1.,(.54+.46*sin(motion.x*(.4+mote.w)+more.x))*(.4+more.y*.63))*min(1.,depth*2.35)*look.x;
      bool streak=motion.y>.02&&mote.w>.6;
      if(look.z>.5) {
        q*=1.+more.z*look.y;
        alpha*=min(1.,size*.19);
      } else {
        // A point cannot be smaller than a pixel or two without flickering: keep its light instead.
        float wide=max(size,2.4);
        alpha*=size*size/(wide*wide);
        gl_PointSize=wide;
      }
      gl_Position=depth<.09||(streak&&look.z<.5)?vec4(2.,2.,2.,1.):vec4(place.xy+q*place.zw*vec2(1.,-1.),0.,1.);
    }
  `;
  const DUST_FRAGMENT = `
    precision highp float;
    uniform vec3 look;
    varying float alpha;
    void main() {
      if(look.z>.5) { gl_FragColor=vec4(vec3(.612,.776,1.)*alpha,1.); return; }
      // The star of the cover: white, #d7efff at .2, #96c7ff at .36, #5295fb at .54, gone at 1.
      float r=length(gl_PointCoord-.5)*2.;
      vec4 a=vec4(.843,.937,1.,1.), b=vec4(.588,.78,1.,.604), c=vec4(.322,.584,.984,.224);
      vec4 s=r<.2?mix(vec4(1.),a,r/.2):r<.36?mix(a,b,(r-.2)/.16):r<.54?mix(b,c,(r-.36)/.18):mix(c,vec4(.188,.424,.914,0.),min(1.,(r-.54)/.46));
      gl_FragColor=vec4(s.rgb*s.a*alpha,1.);
    }
  `;

  /** What one frame is drawn from. Made once and filled again for every frame. */
  const frame = () => ({
    width: 0, height: 0, x: 0, y: 0, lens: 0, unit: 0, grown: 0, field: 0, yaw: 0, pitch: 0, seconds: 0, open: 0, flash: 0,
    show: 0, fog: 0, room: 0, glows: 0, beam: 0, bright: 0, glint: 0, birth: 0, angle: 0, dust: 0, pulse: 0, engine: 0, mx: 0, my: 0,
    perspective: .115, scene: true
  });

  /**
   * The frame for a state `v`: `seconds` of the scene's clock, a canvas of `width` by `height` pixels where a pixel of
   * the stage takes `unit` pixels and the stage starts at `left`, `top`. The formulas are the cover's.
   */
  function derive(f, v, seconds, width, height, unit, left, top, stageHeight) {
    const o = clamp(v[OPEN]), depth = clamp(v[DEPTH]), near = 1 - .5 * depth;
    const square = v[SCALE] * stageHeight / BOX_H * unit, flash = Math.sin(o * Math.PI);
    f.width = width; f.height = height;
    f.x = left + v[X] * unit - BOX_X * square;
    f.y = top + v[Y] * unit - BOX_Y * square;
    f.lens = square * v[ZOOM] * (1 + 2.7 * o * o);
    f.unit = square * v[ZOOM] / .58;
    f.grown = f.unit * (1 + .4 * flash);
    f.field = stageHeight * unit * v[ZOOM];
    f.yaw = v[YAW] + v[SPIN] + .16 * v[SWAY] * Math.sin(.63 * seconds) + v[MX] * .21 * near * v[SWAY];
    f.pitch = v[PITCH] + .075 * v[SWAY] * Math.cos(.54 * seconds) + v[MY] * .14 * near * v[SWAY];
    f.seconds = seconds; f.open = o; f.flash = flash;
    f.show = v[SHOW] * (1 - smooth(o, .53, .97)) * (1 - .4 * depth);
    f.fog = v[FOG] * (1 - smooth(o, .09, .75));
    f.room = v[FOG];
    f.glows = 1 - smooth(o, .24, .89);
    f.beam = (.94 + .06 * Math.sin(seconds * 1.21)) * v[BEAM] * (1 - .45 * depth);
    f.bright = .84 + flash;
    f.glint = Math.sin(seconds * .45 + .63) * .28 * f.unit;
    f.birth = v[BIRTH];
    f.angle = .09 * Math.sin(seconds * .33) + v[BIRTH] * 1.68 + o * .55;
    f.dust = v[DUST] * f.glows;
    f.pulse = Math.max(0, v[PULSE]);
    f.engine = v[ENGINE]; f.mx = v[MX] * near; f.my = v[MY] * near;
    return f;
  }

  /** WebGL on a canvas: `build()` makes the programs and buffers (again after a lost context), `draw(frame)` one picture. */
  function renderer(canvas, transparent) {
    const gl = canvas.getContext('webgl', { alpha: transparent, antialias: true, depth: true, stencil: false,
      powerPreference: 'low-power', preserveDrawingBuffer: false, failIfMajorPerformanceCaveat: true });
    if (!gl) return null;
    const rotation = new Float32Array(9);
    let made = [], s, back, motes, count, points, streaks, lake;
    function program(vertex, fragment, attributes, uniforms) {
      const p = gl.createProgram();
      for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
        const shader = gl.createShader(type);
        gl.shaderSource(shader, source);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) throw Error(gl.getShaderInfoLog(shader));
        gl.attachShader(p, shader);
        gl.deleteShader(shader);
      }
      attributes.forEach((name, i) => gl.bindAttribLocation(p, i, name));
      gl.linkProgram(p);
      if (!gl.getProgramParameter(p, gl.LINK_STATUS) && !gl.isContextLost()) throw Error(gl.getProgramInfoLog(p));
      const at = { program: p };
      for (const name of uniforms) at[name] = gl.getUniformLocation(p, name);
      made.push(() => gl.deleteProgram(p));
      return at;
    }
    function buffer(target, data) {
      const b = gl.createBuffer();
      gl.bindBuffer(target, b);
      gl.bufferData(target, data, gl.STATIC_DRAW);
      made.push(() => gl.deleteBuffer(b));
      return b;
    }
    function build() {
      made = [];
      gl.getExtension('OES_standard_derivatives'); // Without it the S is drawn all the same, with a rougher edge.
      s = program(S_VERTEX, S_FRAGMENT, ['position', 'normal'], ['rotation', 'gate', 'view', 'lens', 'lake', 't', 'tone', 'lamps']);
      back = program(BACK_VERTEX, BACK_FRAGMENT, ['position'], ['seam', 'beam', 'haze', 'extra']);
      motes = program(DUST_VERTEX, DUST_FRAGMENT, ['mote', 'more'], ['place', 'motion', 'turn', 'look']);
      const [vertices, indices] = sculpture(), [field, n, m] = dust();
      s.vertices = buffer(gl.ARRAY_BUFFER, vertices);
      s.indices = buffer(gl.ELEMENT_ARRAY_BUFFER, indices);
      count = indices.length / 2; // Two ribbons with identical tessellation.
      back.vertices = buffer(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]));
      motes.vertices = buffer(gl.ARRAY_BUFFER, field);
      points = n; streaks = m;
      lake = gl.createTexture();
      made.push(() => gl.deleteTexture(lake));
      gl.bindTexture(gl.TEXTURE_2D, lake);
      for (const key of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, key, gl.CLAMP_TO_EDGE);
      for (const key of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, key, gl.LINEAR);
      // Until the picture is there, and if it never comes: the studio lighting alone.
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([103, 132, 165, 255]));
      gl.useProgram(s.program);
      gl.uniform1i(s.lake, 0);
      gl.enableVertexAttribArray(0);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR); // Screen.
      gl.clearColor(0, 0, 0, transparent ? 0 : 1);
    }
    /** The picture the glass refracts and reflects. */
    function environment(image) {
      if (!image || gl.isContextLost()) return;
      gl.bindTexture(gl.TEXTURE_2D, lake);
      try { gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image); } catch { /* the studio lighting stays */ }
    }
    function draw(f) {
      const w = f.width, h = f.height;
      gl.viewport(0, 0, w, h);
      gl.disable(gl.BLEND);
      gl.enable(gl.DEPTH_TEST);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      if (f.show > .003) {
        const c = Math.cos(f.yaw), n = Math.sin(f.yaw), a = Math.cos(f.pitch), b = Math.sin(f.pitch), r = rotation;
        r[0] = c; r[1] = n * b; r[2] = -n * a; r[3] = 0; r[4] = a; r[5] = b; r[6] = n; r[7] = -c * b; r[8] = c * a;
        gl.useProgram(s.program);
        gl.bindBuffer(gl.ARRAY_BUFFER, s.vertices);
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, s.indices);
        gl.enableVertexAttribArray(1);
        gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
        gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);
        gl.uniformMatrix3fv(s.rotation, false, r);
        gl.uniform4f(s.view, 2 * f.x / w - 1, 1 - 2 * f.y / h, .96 * f.lens / w, .96 * f.lens / h);
        gl.uniform1f(s.lens, f.perspective);
        gl.uniform1f(s.t, f.seconds);
        gl.uniform3f(s.tone, f.show, f.engine, f.beam);
        // What a face that looks at us reflects moves twice as far as the S turns: left where they are, the lamps would fill
        // it and turn the whole S to silver. They go after it, most of the way; a wide turn (the opening's) leaves them behind.
        const x = 2 * r[8] * r[6], y = 2 * r[8] * r[7], z = 2 * r[8] * r[8] - 1, after = d => Math.max(-.25, Math.min(.25, .8 * d));
        gl.uniform2f(s.lamps, after(.64 * x + .64 * y + .38 * z - .367), after(.67 * x - .52 * y - .52 * z + .585));
        gl.uniform2f(s.gate, f.open, f.open);
        gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, 0);
        gl.uniform2f(s.gate, f.open, -f.open);
        gl.drawElements(gl.TRIANGLES, count, gl.UNSIGNED_SHORT, count * 2);
      }
      if (!f.scene) return;
      gl.disable(gl.DEPTH_TEST);
      gl.enable(gl.BLEND);
      gl.useProgram(back.program);
      gl.bindBuffer(gl.ARRAY_BUFFER, back.vertices);
      gl.disableVertexAttribArray(1);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
      gl.uniform2f(back.seam, f.x, h - f.y);
      gl.uniform4f(back.beam, f.unit, f.grown, f.beam, f.bright);
      gl.uniform4f(back.haze, .672 * f.unit, .52 * f.unit, f.fog, f.glows);
      gl.uniform4f(back.extra, f.glint, f.pulse, f.engine, f.room);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      if (f.dust > .003) {
        gl.useProgram(motes.program);
        gl.bindBuffer(gl.ARRAY_BUFFER, motes.vertices);
        gl.enableVertexAttribArray(1);
        gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 28, 0);
        gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 28, 16);
        gl.uniform4f(motes.place, 2 * f.x / w - 1, 1 - 2 * f.y / h, 2 / w, 2 / h);
        gl.uniform4f(motes.motion, f.seconds, f.open, f.birth, f.field);
        gl.uniform4f(motes.turn, Math.cos(f.angle), Math.sin(f.angle), f.mx, f.my);
        gl.uniform3f(motes.look, f.dust, f.flash * .09, 0);
        gl.drawArrays(gl.POINTS, 0, points);
        if (f.open > .02) {
          gl.uniform3f(motes.look, f.dust, f.flash * .09, 1);
          gl.drawArrays(gl.LINES, points, streaks);
        }
      }
    }
    /** Everything given back to the graphics card. */
    function free() {
      for (const drop of made) drop();
      made = [];
      const lose = gl.getExtension('WEBGL_lose_context');
      if (lose) lose.loseContext();
    }
    build();
    return { gl, build, environment, draw, free };
  }

  let picture = null;
  /** The picture inside the glass, asked for once. Null if it is not there. */
  const environment = () => picture || (picture = new Promise(done => {
    const image = new Image();
    image.onload = () => done(image);
    image.onerror = () => done(null);
    image.src = new URL('crystal/env.webp', HERE).href;
  }));

  /** A state at rest: the scene whole, the S closed. */
  function rest(v, pose) {
    v.fill(0);
    FIELDS.forEach((name, i) => { v[i] = pose[name]; });
    v[ZOOM] = v[SHOW] = v[BEAM] = v[DUST] = v[FOG] = 1;
    return v;
  }
  const named = pose => {
    const p = typeof pose === 'string' ? POSES[pose] : pose;
    if (!p || typeof p !== 'object') throw new TypeError(`SuspectCrystal: no pose "${pose}"`);
    return p;
  };
  // The assignment was written in Spanish: its names for the same things are taken too.
  const field = (p, i) => p[FIELDS[i]] ?? (i === SCALE ? p.escala : i === DEPTH ? p.profundidad : undefined);
  /** A pose with every number: what is not given is as at home. */
  const filled = pose => {
    const p = named(pose), all = {};
    FIELDS.forEach((name, i) => { all[name] = field(p, i) ?? POSES.home[name]; });
    return all;
  };

  /**
   * One picture, away from the screen: a 2D canvas of `width` by `height` pixels. `pose` as in setPose (in a `stage`
   * of [w, h] pixels, the launcher's by default), `time` the scene's clock in seconds (2.2 by default), `yaw` and
   * `pitch` the S's angles as drawn (otherwise the pose's with the cover's sway at `time`), `flat` without
   * perspective, `transparent` the S alone on nothing, `engine`, `particles: false`, `beam: false`, and `samples`
   * (1, 2 or 4) to draw that many times larger and bring it down.
   */
  async function still(options = {}) {
    const stage = options.stage || STAGE, width = options.width || stage[0], height = options.height || stage[1];
    const samples = options.samples || 1, w = width * samples, h = height * samples;
    const canvas = document.createElement('canvas');
    canvas.width = w; canvas.height = h;
    const r = renderer(canvas, !!options.transparent);
    if (!r) throw Error('SuspectCrystal: WebGL is not available');
    try {
      r.environment(await environment());
      const v = rest(new Float64Array(COUNT), filled(options.pose || 'home')), unit = Math.min(w / stage[0], h / stage[1]);
      v[ENGINE] = options.engine === 'classic' ? 1 : 0;
      v[DUST] = options.particles === false ? 0 : 1;
      v[BEAM] = options.beam === false ? 0 : 1;
      v[OPEN] = options.open || 0;
      const f = derive(frame(), v, options.time ?? 2.2, w, h, unit, (w - stage[0] * unit) / 2, (h - stage[1] * unit) / 2, stage[1]);
      if (options.yaw != null) f.yaw = options.yaw;
      if (options.pitch != null) f.pitch = options.pitch;
      if (options.flat) f.perspective = 0;
      f.scene = !options.transparent;
      r.draw(f);
      // Brought down by halves, each pixel the mean of four: one large step would skip pixels and leave the fine edges jagged.
      let out = canvas;
      for (let n = samples; n > 1 || out === canvas; n /= 2) {
        const next = document.createElement('canvas');
        next.width = width * Math.max(1, n / 2); next.height = height * Math.max(1, n / 2);
        next.getContext('2d').drawImage(out, 0, 0, next.width, next.height);
        out = next;
      }
      return out;
    } finally {
      r.free();
    }
  }

  /**
   * The scene inside `host` (an element of its own, positioned, behind the interface). Options: `pose` ('home'),
   * `engine` ('native'), `quality` ('full'), `reducedMotion` (the system's setting), `particles` (true), `stage`
   * ([1585, 992]), `maxDpr` (2) and `maxPixels` (2560x1440) for the canvas, and `manual: true` for tests, where
   * nothing is drawn or timed until `render(seconds)` is called.
   */
  function mount(host, options = {}) {
    const stage = options.stage || STAGE, manual = !!options.manual;
    const maxDpr = options.maxDpr || 2, maxPixels = options.maxPixels || 2560 * 1440;
    const root = document.createElement('div'), canvas = document.createElement('canvas');
    root.style.cssText = 'position:absolute;inset:0;overflow:hidden;pointer-events:none;background:#020307 center/cover no-repeat';
    canvas.style.cssText = 'position:absolute;inset:0;width:100%;height:100%;display:block';
    root.setAttribute('aria-hidden', 'true');
    root.appendChild(canvas);
    host.appendChild(root);

    const cur = new Float64Array(COUNT), vel = new Float64Array(COUNT), goal = new Float64Array(COUNT), omega = new Float64Array(COUNT).fill(6);
    const dest = new Float64Array(POSE), before = new Float64Array(POSE), f = frame();
    let quality = ['light', 'off'].includes(options.quality) ? options.quality : 'full';
    let reduced = options.reducedMotion ?? matchMedia('(prefers-reduced-motion: reduce)').matches;
    const particles = options.particles !== false;
    // How strong the beam is at rest (1: the cover's). The opening and the way into the game have all of it.
    const beamRest = options.beam ?? 1;
    let paused = false, lost = false, dead = false, focused = document.hasFocus();
    let raf = 0, timer = 0, last = 0, seconds = 0, frames = 0;
    let unit = 1, left = 0, top = 0;
    let phase = '', clock = 0, step = 0, claimed = false, leaving = false, failing = false;
    let introDone = null, playDone = null, guard = 0;
    let gl = null;

    rest(cur, filled(options.pose || 'home'));
    cur[BEAM] = beamRest;
    cur[ENGINE] = options.engine === 'classic' ? 1 : 0;
    goal.set(cur);
    try { gl = renderer(canvas, false); } catch (e) { console.warn('SuspectCrystal', e); }

    /** Springs and travel only in full quality and with motion allowed; otherwise things are where they were asked. */
    const animated = () => quality === 'full' && !reduced;
    const usable = () => !dead && !lost && !!gl && quality !== 'off';
    const alive = () => usable() && (manual || (!paused && !document.hidden));
    /** The still picture, for when WebGL is not there. */
    function plate(on) {
      root.style.backgroundImage = on ? `url("${new URL('crystal/plate.webp', HERE).href}")` : '';
      canvas.style.visibility = on ? 'hidden' : '';
    }
    function aim(i, to, speed) {
      goal[i] = to;
      if (speed) omega[i] = speed;
      if (!speed || !animated()) { cur[i] = to; vel[i] = 0; }
    }
    function travel(pose, speed) {
      for (let i = 0; i < POSE; i++) aim(i, pose[i], speed);
    }
    /** The flash: it rises to `peak` in a ninth of a second and goes. */
    function flash(peak) {
      if (!animated()) return;
      omega[PULSE] = 9; goal[PULSE] = 0; vel[PULSE] = 9 * Math.E * peak;
    }
    /** The scene whole again: the S closed and lit. */
    function whole(speed, full) {
      aim(OPEN, 0, speed); aim(SHOW, 1, speed); aim(BEAM, full ? 1 : beamRest, speed); aim(DUST, 1, speed); aim(FOG, 1, speed);
      aim(BIRTH, 0, speed); aim(SPIN, 0, speed); aim(ZOOM, 1, speed);
    }
    function endIntro(speed) {
      if (phase !== 'intro') return;
      phase = '';
      clearTimeout(guard);
      whole(speed);
      if (!claimed) travel(dest, speed);
      const done = introDone;
      introDone = null;
      done();
    }
    function endPlay(how) {
      if (phase !== 'play') return;
      phase = '';
      clearTimeout(guard);
      const done = playDone;
      playDone = null;
      done(how);
    }
    /** Everything where it was asked to be, now. */
    function settle() {
      endIntro(0);
      cur.set(goal); vel.fill(0);
      if (leaving || failing) endPlay(leaving ? 'complete' : 'fail');
    }
    /** A promise is kept even if no frame comes (a window not shown yet): after this long at most. */
    function promise(ms) {
      clearTimeout(guard);
      if (!manual) guard = setTimeout(() => { settle(); wake(); }, ms);
    }

    /** One step of the scene's clock: the intro's cues, then every spring. True while something still moves. */
    function advance(dt) {
      if (phase === 'intro') {
        clock += dt;
        while (step < INTRO.length && clock >= INTRO[step]) {
          const i = INTRO[step + 1];
          if (i === PULSE) flash(.55);
          else if (i === X) { if (!claimed) travel(dest, INTRO[step + 3]); }
          else aim(i, INTRO[step + 2], INTRO[step + 3]);
          step += 4;
        }
        if (clock >= INTRO_END) endIntro(7);
      }
      if (animated()) seconds += dt;
      let moving = phase === 'intro';
      for (let i = 0; i < COUNT; i++) {
        const d = cur[i] - goal[i], v = vel[i];
        if (d === 0 && v === 0) continue;
        const w = omega[i], e = Math.exp(-w * dt), k = (v + w * d) * dt;
        cur[i] = goal[i] + (d + k) * e;
        vel[i] = (v - w * k) * e;
        const fine = i < 2 ? .02 : 4e-4;
        if (Math.abs(cur[i] - goal[i]) < fine && Math.abs(vel[i]) < fine * 10) { cur[i] = goal[i]; vel[i] = 0; } else moving = true;
      }
      if (phase === 'play' && (leaving ? cur[OPEN] >= 1 : failing && cur[OPEN] < .01)) endPlay(leaving ? 'complete' : 'fail');
      return moving;
    }
    function paint() {
      derive(f, cur, animated() ? seconds : 2.2, canvas.width, canvas.height, unit, left, top, stage[1]);
      if (!particles) f.dust = 0;
      gl.draw(f);
      frames++;
    }
    function tick(now) {
      raf = 0;
      if (!alive()) { last = 0; return; }
      const since = last ? now - last : 1e3;
      // A quick screen is not followed frame by frame: 144 Hz gives 72, 240 Hz gives 120, 280 Hz gives 93. Never under
      // sixty: frames that come a little under 8 ms apart would be halved by a longer wait.
      if (since < 8) { raf = requestAnimationFrame(tick); return; }
      const moving = advance(last ? Math.min(.2, since / 1000) : 1 / 60);
      last = now;
      paint();
      // Travelling: every frame, or thirty a second behind another window. Only swaying: thirty a second, and still behind
      // another window. Nothing to see (the dark after the way in) or nothing that moves: no frame until asked.
      if (moving && focused) raf = requestAnimationFrame(tick);
      else if (moving || (focused && animated() && cur[OPEN] < 1)) timer = setTimeout(wake, 30);
      else last = 0;
    }
    /** Something changed: a frame as soon as the screen takes one. */
    function wake() {
      if (timer) { clearTimeout(timer); timer = 0; }
      if (!raf && !manual && alive()) raf = requestAnimationFrame(tick);
    }
    function stop() {
      if (raf) cancelAnimationFrame(raf);
      if (timer) clearTimeout(timer);
      raf = timer = last = 0;
    }
    /** The canvas takes the size of the element, in pixels of the screen up to the limits given. */
    function fit() {
      if (dead) return;
      const w = root.clientWidth, h = root.clientHeight;
      if (!w || !h) return;
      const ratio = Math.min(devicePixelRatio || 1, maxDpr, Math.sqrt(maxPixels / (w * h)));
      const width = quality === 'off' ? 1 : Math.max(1, Math.round(w * ratio)), height = quality === 'off' ? 1 : Math.max(1, Math.round(h * ratio));
      unit = Math.min(w / stage[0], h / stage[1]) * ratio;
      left = (width - stage[0] * unit) / 2; top = (height - stage[1] * unit) / 2;
      const same = canvas.width === width && canvas.height === height;
      if (!same) { canvas.width = width; canvas.height = height; }
      if (manual || !alive()) return;
      // A canvas that changes size is cleared: draw it again before the screen shows it.
      if (!same) paint();
      wake();
    }
    function lit(image) {
      if (dead || lost) return;
      gl.environment(image);
      wake();
    }

    const onPointer = e => {
      if (e.pointerType === 'touch' || !animated() || paused) return;
      goal[MX] = (e.clientX / innerWidth - .5) * 2; goal[MY] = (e.clientY / innerHeight - .5) * 2;
      omega[MX] = omega[MY] = 5;
      wake();
    };
    const onFocus = e => { focused = e.type === 'focus'; wake(); };
    const onVisible = () => { if (document.hidden) stop(); else wake(); };
    const onLost = e => { e.preventDefault(); lost = true; stop(); plate(true); };
    const onRestored = () => {
      try { gl.build(); } catch (e) { console.warn('SuspectCrystal', e); return; }
      lost = false;
      plate(false);
      environment().then(lit);
      wake();
    };
    const watcher = new ResizeObserver(fit);
    watcher.observe(root);
    addEventListener('resize', fit);
    addEventListener('pointermove', onPointer, { passive: true });
    addEventListener('focus', onFocus);
    addEventListener('blur', onFocus);
    document.addEventListener('visibilitychange', onVisible);
    canvas.addEventListener('webglcontextlost', onLost);
    canvas.addEventListener('webglcontextrestored', onRestored);
    canvas.style.display = quality === 'off' ? 'none' : '';
    if (gl) environment().then(lit); else plate(true);
    fit();
    wake();

    return {
      canvas,
      /** Where the S rests: a name ('home', 'panel', 'center', 'cover') or numbers. `duration` in milliseconds (900); 0 jumps. */
      setPose(pose, timing = {}) {
        const p = named(pose), ms = timing.duration ?? timing['duración'] ?? timing.duracion ?? 900, speed = ms > 0 ? 6000 / ms : 0;
        endPlay('cancelled');
        leaving = failing = false;
        if (phase === 'intro') claimed = true; else whole(5);
        for (let i = 0; i < POSE; i++) { const to = field(p, i); if (to != null) aim(i, to, speed); }
        wake();
      },
      /** 'native' or 'classic': the light of the room and what the glass reflects change a little. */
      setEngine(engine) {
        aim(ENGINE, engine === 'classic' ? 1 : 0, 4);
        wake();
      },
      /**
       * The opening sequence, under two seconds: black, the dust, it gathers, the flash, the S, the camera comes
       * closer, the S goes to the pose last asked. The promise is kept when it is over, however it ended, and within
       * 2.6 seconds even if the window was not shown.
       */
      intro() {
        endPlay('cancelled');
        endIntro(0);
        leaving = failing = false;
        whole(0);
        if (!animated() || !usable() || paused) { wake(); return Promise.resolve(); }
        dest.set(goal.subarray(0, POSE));
        phase = 'intro'; clock = 0; step = 0; claimed = false;
        FIELDS.forEach((name, i) => { cur[i] = goal[i] = POSES.center[name]; vel[i] = 0; });
        cur[SHOW] = goal[SHOW] = cur[BEAM] = goal[BEAM] = cur[DUST] = goal[DUST] = cur[FOG] = goal[FOG] = 0;
        cur[BIRTH] = goal[BIRTH] = 1.5; cur[SPIN] = goal[SPIN] = 1.12; cur[ZOOM] = goal[ZOOM] = .8;
        cur[PULSE] = goal[PULSE] = vel[PULSE] = 0;
        last = 0;
        promise(2600);
        wake();
        return new Promise(done => { introDone = done; });
      },
      /** The intro ends here: what is left of it takes a fifth of a second. */
      skip() {
        endIntro(26);
        wake();
      },
      /**
       * The way into the game. The S goes to the middle and opens as far as `setProgress(0..1)` says; `complete()`
       * takes the camera through the gap and leaves the dark; `fail()` closes the S and puts it back. `done` is kept
       * with 'complete', 'fail' or 'cancelled' (another pose, intro or play was asked). After 'complete' the scene
       * stays dark until `setPose`.
       */
      play() {
        endIntro(26);
        endPlay('cancelled');
        phase = 'play'; leaving = failing = false;
        before.set(goal.subarray(0, POSE));
        whole(5, true);
        if (animated()) {
          FIELDS.forEach((name, i) => aim(i, POSES.center[name], 5));
          aim(OPEN, .05, 4);
        }
        let mine;
        const done = new Promise(kept => { mine = playDone = kept; });
        wake();
        return {
          done,
          setProgress(part) {
            if (playDone !== mine || leaving || failing || !animated()) return;
            // (No wider: the lower half would go behind the card with the progress.)
            aim(OPEN, .05 + .11 * clamp(part), 3.5);
            wake();
          },
          complete() {
            if (playDone !== mine || leaving) return;
            leaving = true; failing = false;
            if (animated() && usable() && !paused) {
              aim(OPEN, 1.1, 4.2);
              flash(1);
              promise(2000);
            } else {
              aim(SHOW, 0, 0); aim(BEAM, 0, 0); aim(DUST, 0, 0); aim(FOG, 0, 0);
              endPlay('complete');
            }
            wake();
          },
          fail() {
            if (playDone !== mine || failing) return;
            failing = true; leaving = false;
            whole(5);
            travel(before, 5);
            if (animated() && usable() && !paused) promise(2500); else endPlay('fail');
            wake();
          }
        };
      },
      /** Nothing is drawn or timed until resume(): for when the game is running. What is asked meanwhile is kept. */
      pause() {
        paused = true;
        stop();
        settle();
      },
      resume() {
        paused = false;
        wake();
      },
      /** The window has the keyboard or not, by the program's word (the page's own focus events say it too). */
      setFocused(on) {
        focused = !!on;
        wake();
      },
      /** 'full': the living scene. 'light': one still frame, drawn again only when something is asked. 'off': nothing. */
      setQuality(to) {
        if (!['full', 'light', 'off'].includes(to)) throw new TypeError(`SuspectCrystal: no quality "${to}"`);
        if (to === quality) return;
        quality = to;
        canvas.style.display = to === 'off' ? 'none' : '';
        stop();
        if (!animated()) { goal[MX] = goal[MY] = 0; settle(); }
        fit();
        wake();
      },
      /** No travel, no sway, no parallax: things are where they are asked to be. */
      setReducedMotion(on) {
        reduced = !!on;
        if (!animated()) { goal[MX] = goal[MY] = 0; settle(); }
        wake();
      },
      /** A frame now, without waiting for the screen; in a manual scene, after `seconds` more of its clock. */
      render(dt = 0) {
        if (!alive()) return;
        if (dt > 0) advance(dt);
        paint();
      },
      /** For tests and measures: what the scene is doing. */
      info() {
        return { quality, reduced, paused, lost, webgl: !!gl, phase, frames, width: canvas.width, height: canvas.height,
          scheduled: !!(raf || timer), moving: cur.some((x, i) => x !== goal[i] || vel[i] !== 0), open: cur[OPEN] };
      },
      /** The canvas, the buffers, the programs, the listeners and the timers are given back. */
      destroy() {
        if (dead) return;
        settle();
        endPlay('cancelled');
        dead = true;
        stop();
        clearTimeout(guard);
        watcher.disconnect();
        removeEventListener('resize', fit);
        removeEventListener('pointermove', onPointer);
        removeEventListener('focus', onFocus);
        removeEventListener('blur', onFocus);
        document.removeEventListener('visibilitychange', onVisible);
        canvas.removeEventListener('webglcontextlost', onLost);
        canvas.removeEventListener('webglcontextrestored', onRestored);
        if (gl) gl.free();
        root.remove();
      }
    };
  }

  window.SuspectCrystal = { mount, still, poses: POSES, stage: STAGE };
})();
