// boom's page script: the viewer of a narrative's figures and mdBook's
// keys, on a narrative's page alone. It reads the page it runs on and
// nothing else, asks for no resource and writes no storage
// (narrative-page; boom-page-shows-each-figure-full-screen-and-steps-through-them).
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

  // The viewer: one `<dialog>`, made the first time a figure is shown,
  // and the element that had the focus before it opened.
  let viewer = null;
  let focused = null;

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
    dialog.append(stage, close);
    close.addEventListener("click", () => dialog.close());
    // A click on the stage outside the copy closes the viewer.
    dialog.addEventListener("click", (event) => {
      if (event.target === stage || event.target === dialog) {
        dialog.close();
      }
    });
    // Each close removes the copy, and leaves the page where it was.
    dialog.addEventListener("close", () => {
      stage.replaceChildren();
      if (focused instanceof HTMLElement && focused.isConnected) {
        focused.focus({ preventScroll: true });
      }
      focused = null;
    });
    document.body.append(dialog);
    viewer = { dialog, stage };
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

  // Shows the figure at `index` in the viewer.
  const show = (index) => {
    const all = figures();
    if (index < 0 || index >= all.length) {
      return;
    }
    const { dialog, stage } = viewer ?? make();
    stage.replaceChildren(copyOf(all[index]));
    if (!dialog.open) {
      focused = document.activeElement;
      dialog.showModal();
    }
    fit();
  };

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

  window.addEventListener("resize", () => {
    if (viewer?.dialog.open) {
      fit();
    }
  });
})();
