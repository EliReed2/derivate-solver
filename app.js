// The page draws what the core returns and decides no rule of calculus.
//
// The core says what is on the stage, where each symbol sits, where arriving
// symbols come from and where leaving ones go, and gives both graphs as
// ready-made paths. This file moves and draws them. It owns five things
// (DE-Q14, DE-Q15): the easing, in style.css; the timer behind Play all;
// which box an arrow key belongs to; the video player's step; and following
// a drag, which it passes on as raw pixels.
import init, { start, act } from "./pkg/tool_shim.js?v=311671206abd";

const SVG = "http://www.w3.org/2000/svg";
const el = (id) => document.getElementById(id);
const make = (tag, text, cls) => {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (cls) node.className = cls;
  return node;
};
const svg = (tag, cls, attributes) => {
  const node = document.createElementNS(SVG, tag);
  if (cls) node.setAttribute("class", cls);
  Object.entries(attributes || {}).forEach(([k, v]) => node.setAttribute(k, v));
  return node;
};

let state = null;
let glossary = "";
let keys = [];
let shapes = {};
let timer = null;
let shown = null; // the function the stage holds
const live = new Map(); // symbol id -> its element

const call = (fn, ...args) => JSON.parse(fn(...args));
const send = (name, value) => draw(call(act, JSON.stringify(state), glossary, name, value));

// ---- the stage

const place = (node, x, y) => {
  node.style.transform = `translate(${x}px, ${y}px)`;
};
const boxy = (kind) => kind === "bar" || kind === "box";

function symbol(g) {
  const node = svg("g");
  node.dataset.id = g.id;
  const line = shapes[g.kind];
  const shape = svg(boxy(g.kind) ? "rect" : line ? "path" : "text");
  if (g.kind === "box") shape.setAttribute("pathLength", "1");
  if (line) shape.setAttribute("d", line);
  else shape.textContent = g.text;
  node.append(shape);
  return node;
}

function dress(node, g) {
  node.setAttribute("class", `glyph ${g.kind} tone-${g.tone}${g.late ? " late" : ""}`);
  const shape = node.firstChild;
  if (boxy(g.kind)) {
    shape.style.width = `${g.w}px`;
    shape.style.height = `${g.h}px`;
  } else if (shapes[g.kind]) {
    shape.style.transform = `scale(${g.w}, ${g.h})`;
  }
}

function drop(id) {
  live.get(id).remove();
  live.delete(id);
}

// Puts exactly these symbols on the stage, with no motion.
function stand(stage, glyphs) {
  stage.classList.add("still");
  [...live.keys()].forEach(drop);
  glyphs.forEach((g) => {
    const node = symbol(g);
    dress(node, g);
    place(node, g.x, g.y);
    stage.append(node);
    live.set(g.id, node);
  });
  stage.getBoundingClientRect(); // settle, so that the next change moves
  stage.classList.remove("still");
}

function drawStage(view, moveMs) {
  const stage = el("stage");
  stage.style.setProperty("--move", `${moveMs}ms`);
  if (!view) {
    stand(stage, []);
    shown = null;
    return;
  }
  stage.setAttribute("viewBox", `0 0 ${view.width} ${view.height}`);
  stage.setAttribute("aria-label", view.line);
  if (shown !== view.key) {
    stand(stage, []);
    shown = view.key;
  }
  if (view.before.length) stand(stage, view.before);
  // the first picture of a function stands still, whatever comes next
  if (!live.size) {
    stand(stage, view.glyphs);
    return;
  }

  // symbols still on their way out from the last move are finished now
  const wanted = new Set([...view.glyphs, ...view.leave].map((g) => g.id));
  live.forEach((node, id) => {
    if (node.classList.contains("gone") || !wanted.has(id)) drop(id);
  });
  view.glyphs.forEach((g) => {
    if (live.has(g.id)) return;
    const node = symbol(g);
    dress(node, g);
    node.classList.add("arriving");
    const [x, y] = g.from || [g.x, g.y];
    place(node, x, y);
    stage.append(node);
    live.set(g.id, node);
  });
  stage.getBoundingClientRect();
  view.glyphs.forEach((g) => {
    const node = live.get(g.id);
    dress(node, g);
    place(node, g.x, g.y);
  });
  view.leave.forEach((g) => {
    const node = live.get(g.id);
    if (!node) return;
    node.classList.add("gone", g.how);
    place(node, g.x, g.y);
  });
}

// ---- the graphs

const line = (cls, x1, y1, x2, y2) => svg("line", cls, { x1, y1, x2, y2 });

function sheet(id, data, graphs) {
  const plot = el(id);
  const [w, h] = [graphs.width, graphs.height];
  const label = (cls, x, y, text) => {
    const node = svg("text", cls, { x, y });
    node.textContent = text;
    return node;
  };
  plot.setAttribute("viewBox", `0 0 ${w} ${h}`);
  const parts = [
    ...data.across.map((t) => line("grid", t.at, 0, t.at, h)),
    ...data.up.map((t) => line("grid", 0, t.at, w, t.at)),
  ];
  if (data.zero_x !== null) parts.push(line("axis", data.zero_x, 0, data.zero_x, h));
  if (data.zero_y !== null) parts.push(line("axis", 0, data.zero_y, w, data.zero_y));
  parts.push(
    ...data.across.map((t) => label("tick across", t.at, h, t.label)),
    ...data.up.map((t) => label("tick up", 0, t.at, t.label)),
  );
  if (id === "upper") {
    parts.push(svg("path", "curve", { d: data.path }));
  } else {
    // the whole curve, faint, and the same curve bright where the point went
    const clip = svg("clipPath", "", { id: "passed" });
    clip.append(svg("rect", "", { y: 0, height: h }));
    parts.push(
      clip,
      svg("path", "curve derived faint", { d: data.path }),
      svg("path", "curve derived traced", { d: data.path, "clip-path": "url(#passed)" }),
    );
  }
  data.holes.forEach(([cx, cy]) => parts.push(svg("circle", "hole", { cx, cy })));
  parts.push(line("follow", 0, 0, 0, h));
  if (id === "upper") parts.push(line("tangent", 0, 0, 0, 0));
  const point = svg("g", "point");
  point.append(svg("circle", "touch"), svg("circle", "dot"));
  parts.push(point);
  plot.replaceChildren(...parts);
}

function drawPoint(p) {
  const graph = el("graph");
  [["upper", p.upper], ["lower", p.lower]].forEach(([id, marker]) => {
    const plot = el(id);
    const point = plot.querySelector(".point");
    if (!point) return;
    const follow = plot.querySelector(".follow");
    follow.setAttribute("x1", p.x);
    follow.setAttribute("x2", p.x);
    point.classList.toggle("absent", !marker);
    point.classList.toggle("outside", Boolean(marker && marker.outside));
    if (marker) point.setAttribute("transform", `translate(${marker.x} ${marker.y})`);
  });
  const tangent = el("upper").querySelector(".tangent");
  tangent.classList.toggle("absent", !p.tangent);
  if (p.tangent) ["x1", "y1", "x2", "y2"].forEach((k, i) => tangent.setAttribute(k, p.tangent[i]));
  const passed = el("lower").querySelector("clipPath rect");
  if (passed) {
    passed.setAttribute("x", p.traced[0]);
    passed.setAttribute("width", p.traced[1]);
  }
  // the graph speaks for itself when it has focus; the words speak otherwise
  el("point-words").setAttribute("aria-live", document.activeElement === graph ? "off" : "polite");
  el("point-words").textContent = p.words;
  graph.setAttribute("aria-valuenow", p.x);
  graph.setAttribute("aria-valuetext", p.words);
}

function drawGraphs(graphs) {
  sheet("upper", graphs.upper, graphs);
  el("lower-box").hidden = !graphs.lower;
  if (graphs.lower) sheet("lower", graphs.lower, graphs);
  else el("lower").replaceChildren();
  el("graph").setAttribute("aria-valuemin", 0);
  el("graph").setAttribute("aria-valuemax", graphs.width);
}

// Follows one finger or the mouse until it lifts, and sends at most one
// place for each picture the screen shows.
function follow(plot) {
  let drag = null;
  const pass = () => {
    if (!drag || !drag.next) return;
    const [x, y] = drag.next;
    const box = plot.getBoundingClientRect();
    if (drag.point) send("point.drag", `${x} ${box.left} ${box.width}`);
    else send("view.drag", `${plot.id} ${drag.x} ${drag.y} ${x} ${y} ${box.width} ${box.height}`);
    [drag.x, drag.y, drag.next] = [x, y, null];
  };
  plot.addEventListener("pointerdown", (e) => {
    if (drag || e.button) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, next: null, point: e.target.closest(".point") !== null };
    plot.setPointerCapture(e.pointerId);
    plot.classList.add(drag.point ? "moving" : "panning");
  });
  plot.addEventListener("pointermove", (e) => {
    if (!drag || e.pointerId !== drag.id) return;
    if (!drag.next) requestAnimationFrame(pass);
    drag.next = [e.clientX, e.clientY];
  });
  const end = (e) => {
    if (!drag || e.pointerId !== drag.id) return;
    pass();
    drag = null;
    plot.classList.remove("moving", "panning");
  };
  plot.addEventListener("pointerup", end);
  plot.addEventListener("pointercancel", end);
}

// ---- everything around them

// Buttons are made once and then updated, so that focus stays where it was.
function buttons(box, list) {
  if (!box.children.length) {
    list.forEach((c) => {
      const b = make("button");
      b.type = "button";
      b.dataset.action = c.name;
      b.dataset.value = c.value;
      b.addEventListener("click", () => send(c.name, c.value));
      box.append(b);
    });
  }
  list.forEach((c, i) => update(box.children[i], c));
}

function update(b, c) {
  b.textContent = c.label;
  // not `disabled`, which would drop the keyboard's place at the last step
  b.setAttribute("aria-disabled", String(!c.enabled));
  if (c.pressed !== undefined) b.setAttribute("aria-pressed", String(c.pressed));
}

// One part for each layer, kept from step to step for the same reason.
function drawLayers(layers) {
  const box = el("layers");
  const seen = new Set();
  layers.forEach((l) => {
    const id = `layer-${l.button.value}`;
    seen.add(id);
    let part = el(id);
    if (!part) {
      part = make("div", undefined, "layer");
      part.id = id;
      const bar = make("div");
      buttons(bar, [l.button]);
      const body = make("div", undefined, "body");
      body.id = `${id}-body`;
      bar.firstChild.setAttribute("aria-controls", body.id);
      part.append(bar, body);
      box.append(part);
    }
    const [bar, body] = part.children;
    buttons(bar, [l.button]);
    bar.firstChild.setAttribute("aria-expanded", String(l.open));
    body.hidden = !l.open;
    if (l.text) {
      body.replaceChildren(make("p", l.text));
    } else {
      const list = make("ol", undefined, "smaller");
      list.append(
        ...l.lines.map((s) => {
          const li = make("li");
          li.append(make("span", s.label, "words"), make("span", s.line, "line"));
          return li;
        }),
      );
      body.replaceChildren(list);
    }
  });
  [...box.children].forEach((part) => {
    part.hidden = !seen.has(part.id);
  });
}

function row(r) {
  const li = make("li");
  li.append(make("span", r.line, "line"), make("span", r.caption, "words"));
  if (r.current) li.setAttribute("aria-current", "step");
  return li;
}

// One rule of the supplement: a box with its name, which the browser opens.
function note(n, t) {
  const box = make("details");
  const name = make("summary");
  const body = make("div", undefined, "body");
  const words = make("div");
  const labelled = (label, text) => {
    const p = make("p");
    p.append(make("strong", label), " ", text);
    return p;
  };
  name.append(make("h3", n.name));
  if (n.formula) words.append(make("p", n.formula, "formula line"));
  words.append(make("p", n.says));
  if (n.why) words.append(labelled(t.note_why, n.why));
  if (n.mistake) words.append(labelled(t.note_mistake, n.mistake));
  const worked = make("div", undefined, "worked");
  worked.append(make("h4", n.examples.length > 1 ? t.note_examples : t.note_example));
  n.examples.forEach((lines) => {
    const list = make("ol");
    list.append(
      ...lines.map((l) => {
        const li = make("li");
        li.append(make("span", l.line, "line"), make("span", l.caption, "words"));
        if (l.why) li.append(make("span", l.why, "words reason"));
        return li;
      }),
    );
    worked.append(list);
  });
  body.append(words, worked);
  box.append(name, body);
  return box;
}

function drawScreen(screen) {
  clearTimeout(timer);
  document.documentElement.dataset.theme = screen.theme;
  document.body.dataset.solved = String(screen.solved);
  el("message").textContent = screen.message;
  el("function").setAttribute("aria-invalid", String(screen.message !== ""));
  el("mark").hidden = !screen.mark;
  if (screen.mark) [...el("mark").children].forEach((part, i) => part.replaceChildren(screen.mark[i]));
  drawStage(screen.stage, screen.move_ms);
  el("caption").textContent = screen.stage ? screen.stage.caption : "";
  el("count").textContent = screen.stage ? screen.stage.count : "";
  drawLayers(screen.stage ? screen.stage.layers : []);
  buttons(el("controls"), screen.controls);
  buttons(el("speeds"), screen.speeds);
  buttons(el("themes"), screen.themes);
  el("steps").hidden = !screen.rows.length;
  el("rows").replaceChildren(...screen.rows.map(row));
  if (screen.playing) timer = setTimeout(() => send("play.tick", ""), screen.wait_ms);
}

function draw(result) {
  if (result.error) {
    clearTimeout(timer);
    el("message").textContent = result.error;
    return;
  }
  const ui = result.ok;
  state = ui.state;
  if (ui.fixed) furnish(ui.fixed);
  if (ui.screen) drawScreen(ui.screen);
  if (ui.graphs) drawGraphs(ui.graphs);
  if (ui.view) buttons(el("view"), ui.view);
  drawPoint(ui.point);
}

// The words and videos that stay the same for the whole visit.
function furnish(fixed) {
  const { title, intro, text: t } = fixed.text;
  keys = fixed.keys;
  shapes = Object.fromEntries(fixed.shapes);
  document.title = title;
  const words = {
    title,
    intro,
    "input-label": t.input_label,
    "input-help": t.input_help,
    solve: t.solve,
    "steps-heading": t.steps_heading,
    "speed-label": t.speed_label,
    "theme-label": t.theme_label,
    "graph-heading": t.graph_heading,
    "graph-intro": t.graph_intro,
    "upper-name": t.function_name,
    "lower-name": t.derivative_name,
    "notes-heading": t.notes_heading,
    "notes-intro": t.notes_intro,
    "videos-heading": t.videos_heading,
    "videos-intro": t.videos_intro,
  };
  Object.entries(words).forEach(([id, text]) => {
    el(id).textContent = text;
  });
  el("function").value = fixed.typed;
  el("stage-box").setAttribute("aria-label", t.stage_label);
  el("controls").setAttribute("aria-label", t.controls_label);
  el("graph").setAttribute("aria-label", t.graph_label);
  el("view").setAttribute("aria-label", t.view_label);
  el("notes").replaceChildren(...fixed.notes.map((n) => note(n, t)));
  el("manim-labels").textContent = JSON.stringify({
    play: t.player_play,
    pause: t.player_pause,
    back: t.player_back,
    backName: t.player_back_name,
    next: t.player_next,
    nextName: t.player_next_name,
    restart: t.player_restart,
    count: t.player_count,
    everyStep: t.player_every_step,
    failed: t.player_failed,
  });
  fixed.videos.forEach((v) => {
    const box = make("article");
    const player = make("div");
    player.dataset.manim = v.id;
    box.append(make("h3", v.heading), player);
    el("videos").append(box);
  });
}

function listen() {
  el("function").addEventListener("input", (e) => send("function.type", e.target.value));
  el("form").addEventListener("submit", (e) => {
    e.preventDefault();
    send("function.solve", el("function").value);
    if (document.body.dataset.solved === "true") el("stage-box").focus();
    else el("function").focus();
  });
  // the graph takes its arrow keys when it has focus; the stage takes the rest
  document.addEventListener("keydown", (e) => {
    const box = e.target.closest("#graph-side") ? "graph" : "stage";
    const key = keys.find((k) => k.key === e.key && k.place === box);
    const elsewhere = e.target.closest("input, [data-manim]");
    if (!key || elsewhere || e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    e.preventDefault();
    send(key.name, key.value);
  });
  follow(el("upper"));
  follow(el("lower"));
}

async function main() {
  await init();
  const strings = await (await fetch("data/strings.json?v=311671206abd")).text();
  const stage = await (await fetch("data/stage.json?v=311671206abd")).text();
  glossary = await (await fetch("data/glossary.md?v=311671206abd")).text();
  const first = call(start, strings, glossary, stage);
  draw(first);
  if (first.ok) listen();
  document.body.dataset.ready = "true";
  if (first.ok) await import("./manim/player.js?v=311671206abd");
}

main();
