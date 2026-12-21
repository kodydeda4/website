use crate::components::ThemeToggle;
use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
	let mut year = use_signal(|| None::<i32>);

	use_effect(move || {
		spawn(async move {
			if let Ok(y) = document::eval("return new Date().getFullYear();")
				.join::<i32>()
				.await
			{
				year.set(Some(y));
			}
		});
	});

	rsx! {
		footer { class: "mx-auto w-full max-w-3xl px-6",
			div { class: "flex items-center justify-between gap-4 border-t py-8",
				p { class: "text-sm text-muted-foreground",
					"© "
					if let Some(year) = year() {
						"{year} "
					}
					"Kody Deda"
				}
				ThemeToggle {}
			}
		}
	}
}
