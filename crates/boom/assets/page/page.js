// boom's page script: the viewer of a narrative's figures and mdBook's
// keys, the words that a note is on, taken from the person's selection,
// and the page held while the person's key waits for a touch, on a
// narrative's page alone. It reads the page it runs on and nothing else,
// asks for no resource and writes no storage: each form is the browser's
// own request
// (boom-page-shows-each-figure-full-screen-and-steps-through-them,
// each-field-says-what-it-takes-in-the-persons-words,
// no-page-loses-what-a-person-has-typed,
// a-wait-or-a-failure-shows-where-the-person-acted).
(() => {
  // biome-ignore lint/suspicious/noRedundantUseStrict: a classic script, which `<script src>` runs outside strict mode, not a module.
  "use strict";

  const main = document.querySelector("main");
  if (!main) {
    return;
  }

  // The figures of the page, in its order: each image and each Mermaid
  // diagram of `<main>`, found when the reader acts, so a diagram that
  // Mermaid draws later is one too. Each gets the class `figure`.
  const figures = () => {
    const found = Array.from(main.querySelectorAll("img, pre.mermaid"));
    for (const figure of found) {
      figure.classList.add("figure");
    }
    return found;
  };
  figures();

  // The viewer: one `<dialog>`, made the first time a figure is shown;
  // the element that had the focus before it opened; and the place of the
  // figure that it shows.
  let viewer = null;
  let focused = null;
  let shown = -1;

  // The least horizontal move of a swipe, in CSS pixels.
  const SWIPE = 50;

  const button = (name, words, mark) => {
    const made = document.createElement("button");
    made.type = "button";
    made.className = name;
    made.setAttribute("aria-label", words);
    made.textContent = mark;
    return made;
  };

  const make = () => {
    const dialog = document.createElement("dialog");
    dialog.className = "viewer";
    dialog.setAttribute("aria-label", "Figure");
    const stage = document.createElement("div");
    stage.className = "stage";
    const close = button("close", "Close", "×");
    const controls = document.createElement("div");
    controls.className = "controls";
    const previous = button("previous", "Previous figure", "←");
    const place = document.createElement("span");
    place.className = "place";
    place.setAttribute("aria-live", "polite");
    const next = button("next", "Next figure", "→");
    controls.append(previous, place, next);
    dialog.append(stage, controls, close);
    close.addEventListener("click", () => dialog.close());
    previous.addEventListener("click", () => step(-1));
    next.addEventListener("click", () => step(1));
    // A horizontal swipe longer than its vertical move steps: to the left
    // shows the figure after, to the right the figure before. A shorter
    // move is a tap, which the click handles.
    let touch = null;
    dialog.addEventListener(
      "touchstart",
      (event) => {
        const [first] = event.touches;
        touch = event.touches.length === 1 ? { x: first.clientX, y: first.clientY } : null;
      },
      { passive: true },
    );
    dialog.addEventListener("touchend", (event) => {
      const [end] = event.changedTouches;
      if (!touch || !end) {
        return;
      }
      const across = end.clientX - touch.x;
      const down = end.clientY - touch.y;
      touch = null;
      if (Math.abs(across) >= SWIPE && Math.abs(across) > Math.abs(down)) {
        step(across < 0 ? 1 : -1);
      }
    });
    dialog.addEventListener("touchcancel", () => {
      touch = null;
    });
    // A click on the stage outside the copy closes the viewer.
    dialog.addEventListener("click", (event) => {
      if (event.target === stage || event.target === dialog) {
        dialog.close();
      }
    });
    // Each close removes the copy, and leaves the page where it was.
    dialog.addEventListener("close", () => {
      stage.replaceChildren();
      shown = -1;
      if (focused instanceof HTMLElement && focused.isConnected) {
        focused.focus({ preventScroll: true });
      }
      focused = null;
    });
    document.body.append(dialog);
    viewer = { dialog, stage, place, previous, next };
    return viewer;
  };

  // The width and height of a copy's figure: an image's own, or a
  // diagram's from its view box.
  const sizeOf = (copy) => {
    if (copy instanceof HTMLImageElement) {
      return [copy.naturalWidth, copy.naturalHeight];
    }
    const svg = copy.querySelector("svg");
    const box = svg?.viewBox?.baseVal;
    return box ? [box.width, box.height] : [0, 0];
  };

  // The copy fills the stage's width or its height, its proportions kept.
  const fit = () => {
    const copy = viewer?.stage.firstElementChild;
    if (!copy) {
      return;
    }
    const [width, height] = sizeOf(copy);
    if (!width || !height) {
      return;
    }
    const stage = viewer.stage;
    const style = getComputedStyle(stage);
    const room = [
      stage.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
      stage.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom),
    ];
    const scale = Math.min(room[0] / width, room[1] / height);
    const target = copy instanceof HTMLImageElement ? copy : copy.querySelector("svg");
    target.style.width = `${width * scale}px`;
    target.style.height = `${height * scale}px`;
  };

  // A copy of a figure, which the page keeps as it is.
  const copyOf = (figure) => {
    const copy = figure.cloneNode(true);
    copy.removeAttribute("id");
    copy.className = "copy";
    if (copy instanceof HTMLImageElement) {
      copy.addEventListener("load", fit);
    } else {
      const svg = copy.querySelector("svg");
      if (svg) {
        svg.style.removeProperty("max-width");
        svg.removeAttribute("width");
        svg.removeAttribute("height");
      }
    }
    return copy;
  };

  // Shows the figure at `index` in the viewer, and its place. An index
  // past either end changes nothing.
  const show = (index) => {
    const all = figures();
    if (index < 0 || index >= all.length) {
      return;
    }
    const { dialog, stage, place, previous, next } = viewer ?? make();
    shown = index;
    stage.replaceChildren(copyOf(all[index]));
    place.textContent = `${index + 1} of ${all.length}`;
    previous.setAttribute("aria-disabled", String(index === 0));
    next.setAttribute("aria-disabled", String(index === all.length - 1));
    if (!dialog.open) {
      focused = document.activeElement;
      dialog.showModal();
    }
    fit();
  };

  // Shows the figure `by` places after the one shown, or before it.
  const step = (by) => {
    if (viewer?.dialog.open) {
      show(shown + by);
    }
  };

  // Whether the reader writes in `target`: a field, or an element that
  // they edit.
  const editing = (target) =>
    target instanceof Element &&
    (target.closest("input, textarea, select") !== null ||
      (target instanceof HTMLElement && target.isContentEditable));

  // No key acts in a field, with Alt, Control or Meta held, while an input
  // method composes, or when another handler took it.
  document.addEventListener("keydown", (event) => {
    if (
      event.defaultPrevented ||
      event.isComposing ||
      event.altKey ||
      event.ctrlKey ||
      event.metaKey ||
      editing(event.target)
    ) {
      return;
    }
    if (viewer?.dialog.open) {
      const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
      if (by) {
        event.preventDefault();
        step(by);
      }
      return;
    }
    // mdBook's keys: Left and Right open the narratives before and after
    // the page in the book's order, and `/` and `s` put the cursor in the
    // search, which they write nothing in.
    const rel = { ArrowLeft: "prev", ArrowRight: "next" }[event.key];
    if (rel) {
      const link = document.querySelector(`a[rel="${rel}"]`);
      if (link) {
        event.preventDefault();
        window.location.assign(link.href);
      }
      return;
    }
    if (event.key === "/" || event.key === "s") {
      const search = document.querySelector('input[name="q"]');
      if (search) {
        event.preventDefault();
        search.focus();
      }
    }
  });

  document.addEventListener("click", (event) => {
    const figure = event.target instanceof Element && event.target.closest(".figure");
    if (!figure || !main.contains(figure)) {
      return;
    }
    const index = figures().indexOf(figure);
    if (index >= 0) {
      event.preventDefault();
      show(index);
    }
  });

  // The Figures control, which the page hides until the script runs,
  // shows the first figure.
  const control = document.querySelector("button.figures");
  if (control) {
    control.hidden = false;
    control.addEventListener("click", () => show(0));
  }

  window.addEventListener("resize", () => {
    if (viewer?.dialog.open) {
      fit();
    }
  });

  // The words that a note is on: those that the person selected inside
  // the paragraph of the form that they open, each run of white space one
  // space, in the form's hidden `selected`, shown above the note box as a
  // quote with Clear. A selection outside the paragraph puts nothing
  // there.
  const noteForms = () => Array.from(main.querySelectorAll("details.write form"));
  const actForms = () => Array.from(main.querySelectorAll("form.round"));

  // The words of `details`' paragraph that the person has selected, or
  // none: the statement's heading or the paragraph's text holds the whole
  // selection.
  const selectedIn = (details) => {
    const section = details.closest("section.p, section.title");
    const words = section?.querySelector(":scope > .text, :scope > h1");
    const selection = window.getSelection();
    if (!words || !selection || selection.isCollapsed || selection.rangeCount === 0) {
      return null;
    }
    if (!words.contains(selection.getRangeAt(0).commonAncestorContainer)) {
      return null;
    }
    const text = selection.toString().replace(/\s+/g, " ").trim();
    return text === "" ? null : text;
  };

  const choose = (form, words) => {
    const quote = form.querySelector(".quote.chosen");
    form.elements.selected.value = words;
    if (quote) {
      quote.querySelector(".words").textContent = words;
      quote.hidden = words === "";
    }
  };

  // Each quote gets Clear, which empties it and the form's `selected`.
  for (const form of noteForms()) {
    const quote = form.querySelector(".quote.chosen");
    if (quote) {
      const clear = document.createElement("button");
      clear.type = "button";
      clear.className = "clear";
      clear.textContent = "Clear";
      clear.addEventListener("click", () => choose(form, ""));
      quote.append(" ", clear);
    }
  }

  // A press on a form's summary can take the selection away before the
  // form opens, so the words are read on the press too.
  let pressed = null;
  document.addEventListener(
    "pointerdown",
    (event) => {
      const summary =
        event.target instanceof Element && event.target.closest("details.write > summary");
      pressed = summary
        ? { details: summary.parentElement, words: selectedIn(summary.parentElement) }
        : null;
    },
    true,
  );
  for (const details of main.querySelectorAll("details.write")) {
    details.addEventListener("toggle", () => {
      if (!details.open) {
        return;
      }
      const form = details.querySelector("form");
      const words = selectedIn(details) ?? (pressed?.details === details ? pressed.words : null);
      pressed = null;
      if (form && words) {
        choose(form, words);
      }
    });
  }

  // While a form's act waits for the key, the form shows the box that
  // asks for the touch, and each other note and act form is disabled
  // until the answer comes, so nothing that the person starts there is
  // lost. The form takes with it the words of each other note form that
  // is open, which the page of the answer draws open again.
  const asking = document.querySelector("template.asking");
  let sent = null;
  const acts = { accept: "accept", "send-back": "send back", drop: "drop" };
  const add = (form, name, value) => {
    const input = document.createElement("input");
    input.type = "hidden";
    input.name = name;
    input.value = value;
    input.dataset.kept = "";
    form.append(input);
  };
  document.addEventListener("submit", (event) => {
    const form = event.target;
    if (
      !(form instanceof HTMLFormElement) ||
      !(noteForms().includes(form) || actForms().includes(form))
    ) {
      return;
    }
    if (sent) {
      event.preventDefault();
      return;
    }
    sent = form;
    for (const other of noteForms()) {
      const details = other.closest("details");
      const words = other.elements.words.value;
      const selected = other.elements.selected.value;
      if (other !== form && details?.open && (words.trim() !== "" || selected !== "")) {
        add(form, "keep", other.dataset.at);
        add(form, "keep-words", words);
        add(form, "keep-selected", selected);
      }
    }
    if (asking) {
      const box = asking.content.firstElementChild.cloneNode(true);
      const act = form.dataset.act ?? acts[event.submitter?.value] ?? "act";
      for (const word of box.querySelectorAll(".act")) {
        word.textContent = act;
      }
      box.dataset.sent = "";
      form.append(box);
    }
    for (const other of [...noteForms(), ...actForms()]) {
      if (other !== form) {
        for (const control of other.elements) {
          control.disabled = true;
        }
      }
    }
    // The form's own controls are disabled once the browser has read
    // them for the request.
    window.setTimeout(() => {
      for (const control of form.elements) {
        if (control instanceof HTMLButtonElement) {
          control.disabled = true;
        }
      }
    }, 0);
  });

  // A page that the browser shows again from its history takes forms
  // again.
  window.addEventListener("pageshow", (event) => {
    if (!event.persisted || !sent) {
      return;
    }
    for (const kept of sent.querySelectorAll("[data-kept], [data-sent]")) {
      kept.remove();
    }
    for (const form of [...noteForms(), ...actForms()]) {
      for (const control of form.elements) {
        control.disabled = false;
      }
    }
    sent = null;
  });
})();
