use crate::components::icons::{Monitor, Moon, Sun};
use dioxus::prelude::*;

pub const THEME_SCRIPT: &str = r#"
(() => {
  const media = matchMedia("(prefers-color-scheme: dark)");
  window.__applyTheme = (theme) => {
    const dark = theme === "dark" || (theme === "system" && media.matches);
    document.documentElement.classList.toggle("dark", dark);
    document.documentElement.style.colorScheme = dark ? "dark" : "light";
  };
  const current = () => localStorage.getItem("theme") || "system";
  media.addEventListener("change", () => window.__applyTheme(current()));
  window.__applyTheme(current());
})();
"#;

const OPTIONS: [&str; 3] = ["system", "light", "dark"];

#[component]
pub fn ThemeToggle() -> Element {
	let mut theme = use_signal(|| None::<String>);

	use_effect(move || {
		spawn(async move {
			let stored = document::eval(r#"return localStorage.getItem("theme") || "system";"#)
				.join::<String>()
				.await
				.unwrap_or_else(|_| "system".into());
			theme.set(Some(stored));
		});
	});

	let mut select = move |value: &'static str| {
		theme.set(Some(value.to_string()));
		document::eval(&format!(
			r#"localStorage.setItem("theme", "{value}"); window.__applyTheme("{value}");"#
		));
	};

	rsx! {
		div { role: "group", class: "flex items-center gap-0.5 rounded-lg bg-subtle p-0.5",
			for value in OPTIONS {
				button {
					r#type: "button",
					aria_label: value,
					aria_pressed: theme().as_deref() == Some(value),
					class: "inline-flex h-6 min-w-7 items-center justify-center rounded-md px-1.5 text-muted-foreground transition-colors hover:text-foreground aria-pressed:bg-background aria-pressed:text-foreground aria-pressed:shadow-sm",
					onclick: move |_| select(value),
					match value {
						"system" => rsx! {
							Monitor { class: "size-4" }
						},
						"light" => rsx! {
							Sun { class: "size-4" }
						},
						_ => rsx! {
							Moon { class: "size-4" }
						},
					}
				}
			}
		}
	}
}
