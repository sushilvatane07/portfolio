# SushilVatane.dev — Personal Portfolio

A fast, lightweight, and fully responsive personal portfolio website  Built with HTML5, CSS3, and Rust compiled to WebAssembly.

---

##  Features

* **Codeforces-Inspired Aesthetic:** Clean, high-density boxed layout featuring problem-status tables, problem tags for skills, and a classic user-profile sidebar with rank styling.
* **Multilingual (`i18n`) Support:** Instant client-side language switching across **English (`en`)**, **Hindi (`hi`)**, **Marathi (`mr`)**, and **Spanish (`es`)**, persisted via `localStorage`.
* **Light & Dark Mode:** Automatic system color-scheme detection (`prefers-color-scheme`) with a manual theme toggle button.
* **Hash-Based SPA Routing & Dedicated Pages:**
  * Dynamic in-page views for `#resume`, `#project-etl`, `#project-trustme`, `#project-mysterysql`, `#project-resumeit`, and `#experience-details`.
  * Dedicated `skills.html` page providing a complete technical proficiency matrix and project-to-skill mapping.
* **Universal Resume PDF Download:** Direct download support for `SushilVatane_Resume.pdf`.
* **Responsive Across All Devices:**
  * **Desktop & Ultra-Wide (`1280px+`):** Two-column layout with main content and profile sidebar.
  * **Tablets (`601px – 860px`):** Full-width main column with a side-by-side 2-column profile/notice footer grid.
  * **Mobile Phones (`≤ 600px`):** Touch-scrollable navigation bar and automatic conversion of wide tables into readable stacked cards.
  * **Print-Ready (`@media print`):** Hides navigation controls and buttons for clean PDF/paper printing.

---

##  Project Structure

```text
├──520.png                    # Profile photo
├── index.html                # Main portfolio page (About, Projects, Experience, Education, Skills, Resume view)
├── skills.html               # Dedicated "All Skills & Technical Proficiencies" page
├── styles.css                # Responsive stylesheet, light/dark theme variables, mobile card tables, print styles
├── src/lib.rs                # Rust (WebAssembly): language switch, hash router, theme toggle
├── data/content.json         # Translations and project page content
├── pkg/                      # Compiled WebAssembly and loader (generated)
├── SushilVatane_Resume.pdf   # Official downloadable PDF resume
└── README.md                 # Project documentation
```

---



##  Deployment

This portfolio can be hosted for free on any static hosting provider:

* **GitHub Pages:** Push the files to the `main` branch of your repository and enable **Settings → Pages → Deploy from a branch (`main` / `root`)**.
* **Vercel / Netlify / Render:** Import your GitHub repository, leave the build command blank, and set the publish/output directory to `./`.

---

## Contact

* **Name:** Sushil Vatane
* **Location:** Latur, Maharashtra 413512, India
* **Email:** [sushilwatane8698@gmail.com](mailto:sushilwatane8698@gmail.com)
* **GitHub:** [github.com/sushilvatane07](https://github.com/sushilvatane07)
* **LinkedIn:** [linkedin.com/in/sushilvatane](https://www.linkedin.com/in/sushilvatane)

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.100
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/portfolio.wasm
```

Preview with `python3 -m http.server` (WebAssembly does not load from `file://`).
