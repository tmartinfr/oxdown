const lightModeToggle = document.getElementById("lightModeToggle");
const root = document.documentElement;
const highlightTheme = document.getElementById("highlight-theme");

lightModeToggle.setAttribute(
  "aria-label",
  root.classList.contains("light-mode") ? "Toggle dark mode" : "Toggle light mode",
);

// Toggle light mode
lightModeToggle.addEventListener("click", () => {
  root.classList.toggle("light-mode");

  if (root.classList.contains("light-mode")) {
    lightModeToggle.setAttribute("aria-label", "Toggle dark mode");
    localStorage.setItem("theme", "light");
    if (highlightTheme) {
      highlightTheme.href = "/css/github.min.css";
    }
  } else {
    lightModeToggle.setAttribute("aria-label", "Toggle light mode");
    localStorage.setItem("theme", "dark");
    if (highlightTheme) {
      highlightTheme.href = "/css/github-dark.min.css";
    }
  }
});
