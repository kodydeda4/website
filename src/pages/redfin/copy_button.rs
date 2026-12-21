use crate::components::icons::{Check, Copy};
use dioxus::prelude::*;

const INSTALL_CMD: &str = "brew install --cask kodydeda4/tap/redfin";

#[component]
pub fn CopyButton() -> Element {
	let mut copied = use_signal(|| false);
	let mut toast = use_signal(|| false);

	let copy = move |_| async move {
		copied.set(true);
		toast.set(true);
		let _ = document::eval(&format!(
			r#"
            await navigator.clipboard.writeText("{INSTALL_CMD}");
            await new Promise((r) => setTimeout(r, 2000));
            return true;
            "#
		))
		.join::<bool>()
		.await;
		copied.set(false);
		toast.set(false);
	};

	rsx! {
		button {
			r#type: "button",
			onclick: copy,
			class: "flex h-11 w-full items-center justify-center gap-2 rounded-full bg-subtle px-6 text-foreground transition hover:bg-muted active:scale-98",
			code { class: "font-mono text-xs", "{INSTALL_CMD}" }
			if copied() {
				Check { class: "size-4 shrink-0" }
			} else {
				Copy { class: "size-4 shrink-0" }
			}
		}
		if toast() {
			div { class: "fixed bottom-4 right-4 z-50 flex items-center gap-2 rounded-xl bg-subtle px-4 py-3 text-sm text-foreground shadow-lg shadow-black/20",
				Check { class: "size-4" }
				"Copied to clipboard"
			}
		}
	}
}
