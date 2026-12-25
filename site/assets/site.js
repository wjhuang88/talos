// Local enhancements only. Navigation and examples also work without JavaScript.
(function () {
  "use strict";

  var year = document.querySelector("[data-site-year]");
  if (year) year.textContent = String(new Date().getFullYear());

  // The two languages use matching section IDs.
  var locale = document.querySelector(".talos-locale");
  if (locale) {
    var page = locale.getAttribute("href");
    function matchSection() {
      var hash = window.location.hash;
      locale.setAttribute("href", page + (document.getElementById(hash.slice(1)) ? hash : ""));
    }
    matchSection();
    window.addEventListener("hashchange", matchSection);
  }

  if (!navigator.clipboard || typeof navigator.clipboard.writeText !== "function") return;

  var zh = document.documentElement.lang === "zh-CN";
  var copy = zh ? "复制" : "Copy";
  var copied = zh ? "已复制" : "Copied";
  var failed = zh ? "请手动复制" : "Copy manually";

  document.querySelectorAll(".talos-codeblock").forEach(function (block) {
    var code = block.querySelector("pre code");
    if (!code) return;

    var button = document.createElement("button");
    button.type = "button";
    button.className = "talos-codeblock__copy";
    button.textContent = copy;
    button.setAttribute("aria-live", "polite");
    var timer;

    button.addEventListener("click", async function () {
      clearTimeout(timer);
      try {
        await navigator.clipboard.writeText(code.textContent);
        button.textContent = copied;
      } catch {
        button.textContent = failed;
      }
      timer = setTimeout(function () {
        button.textContent = copy;
      }, 2200);
    });

    block.appendChild(button);
  });
})();
