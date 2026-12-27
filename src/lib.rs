use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Document, Element, HtmlElement, HtmlSelectElement, Window};

struct App {
    win: Window,
    doc: Document,
    data: Value,
    lang: String,
    originals: Vec<(Element, String)>,
}

impl App {
    /// Label in the current language, falling back to English.
    fn label(&self, key: &str) -> &str {
        self.data["t"][&self.lang][key]
            .as_str()
            .or_else(|| self.data["d"][key].as_str())
            .unwrap_or("")
    }

    /// Show a detail page for the URL hash, or the normal sections.
    fn route(&self, scroll: bool) -> Result<(), JsValue> {
        let Some(detail) = self.doc.get_element_by_id("detail") else { return Ok(()) };
        let hash = self.win.location().hash()?;
        let hash = hash.trim_start_matches('#');
        let page = self.data["p"].get(hash);

        let boxes = self.doc.query_selector_all("main>.box")?;
        for i in 0..boxes.length() {
            let el: HtmlElement = boxes.get(i).unwrap().dyn_into()?;
            if el.id() != "detail" {
                el.style().set_property("display", if page.is_some() { "none" } else { "" })?;
            }
        }
        let style = detail.clone().dyn_into::<HtmlElement>()?.style();

        let Some(p) = page else {
            style.set_property("display", "none")?;
            if scroll {
                if let Some(target) = self.doc.get_element_by_id(hash) {
                    target.scroll_into_view();
                }
            }
            return Ok(());
        };

        let s = |k: &str| p[k].as_str().unwrap_or("");
        let or = |v: &'static str, k: &str| p[k].as_str().map(str::to_owned).unwrap_or(v.into());
        let github = match s("g") {
            "" => String::new(),
            url => format!(r#"<p><a class="btn" href="{url}" target="_blank" rel="noopener">GitHub &rarr;</a></p>"#),
        };
        let back_key = or(if s("b").is_empty() { "back" } else { "backx" }, "bk");
        style.set_property("display", "")?;
        detail.set_inner_html(&format!(
            r#"<h2>&rarr; {}</h2><div class="in"><p class="stk">{}</p>{github}<h3>{}</h3>{}<p><a href="{}">{}</a></p></div>"#,
            s("n"),
            s("s"),
            self.label(&or("core", "k")),
            s("h"),
            or("#projects", "b"),
            self.label(&back_key),
        ));
        if let Some(dl) = self.doc.get_element_by_id("dl") {
            dl.set_text_content(Some(self.label("dl_pdf")));
        }
        if scroll {
            self.win.scroll_to_with_x_and_y(0.0, 0.0);
        }
        Ok(())
    }

    fn set_lang(&mut self, lang: &str) -> Result<(), JsValue> {
        self.lang = lang.to_owned();
        for (el, original) in &self.originals {
            let key = el.get_attribute("data-k").unwrap_or_default();
            el.set_inner_html(self.data["t"][lang][&key].as_str().unwrap_or(original));
        }
        if let Some(root) = self.doc.document_element() {
            root.set_attribute("lang", lang)?;
        }
        save(&self.win, "lang", lang);
        self.route(false)
    }
}

fn load(win: &Window, key: &str) -> Option<String> {
    win.local_storage().ok()??.get_item(key).ok()?
}

fn save(win: &Window, key: &str, value: &str) {
    if let Ok(Some(store)) = win.local_storage() {
        let _ = store.set_item(key, value);
    }
}

fn listen(target: &web_sys::EventTarget, event: &str, f: impl FnMut() + 'static) -> Result<(), JsValue> {
    let cb = Closure::<dyn FnMut()>::new(f);
    target.add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())?;
    cb.forget(); // listeners live as long as the page
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let win = web_sys::window().ok_or("no window")?;
    let doc = win.document().ok_or("no document")?;
    let data: Value = serde_json::from_str(include_str!("../data/content.json"))
        .map_err(|e| e.to_string())?;

    let nodes = doc.query_selector_all("[data-k]")?;
    let mut originals = Vec::new();
    for i in 0..nodes.length() {
        let el: Element = nodes.get(i).unwrap().dyn_into()?;
        let html = el.inner_html();
        originals.push((el, html));
    }

    let app = Rc::new(RefCell::new(App {
        win: win.clone(),
        doc: doc.clone(),
        data,
        lang: "en".into(),
        originals,
    }));

    if let Some(select) = doc.get_element_by_id("l") {
        let select: HtmlSelectElement = select.dyn_into()?;
        if let Some(saved) = load(&win, "lang") {
            if saved == "en" || app.borrow().data["t"].get(&saved).is_some() {
                select.set_value(&saved);
                app.borrow_mut().set_lang(&saved)?;
            }
        }
        let (a, s) = (app.clone(), select.clone());
        listen(&select, "change", move || {
            let _ = a.borrow_mut().set_lang(&s.value());
        })?;
    }

    let a = app.clone();
    listen(&win, "hashchange", move || {
        let _ = a.borrow().route(true);
    })?;
    app.borrow().route(true)?;

    let root = doc.document_element().ok_or("no root")?;
    if let Some(theme) = load(&win, "theme").filter(|t| t == "light" || t == "dark") {
        root.set_attribute("data-theme", &theme)?;
    }
    if let Some(button) = doc.get_element_by_id("t") {
        let w = win.clone();
        listen(&button, "click", move || {
            let dark = root.get_attribute("data-theme").map(|t| t == "dark").unwrap_or_else(|| {
                matches!(w.match_media("(prefers-color-scheme: dark)"), Ok(Some(m)) if m.matches())
            });
            let next = if dark { "light" } else { "dark" };
            let _ = root.set_attribute("data-theme", next);
            save(&w, "theme", next);
        })?;
    }
    Ok(())
}
