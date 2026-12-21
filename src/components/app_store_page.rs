use crate::apps::App;
use crate::components::icons::{Apple, GitHub};
use crate::components::{button, Seo};
use dioxus::prelude::*;

#[component]
pub fn AppStorePage(
	app: App,
	path: &'static str,
	app_store_url: &'static str,
	github_url: &'static str,
	screenshots: [&'static str; 3],
) -> Element {
	rsx! {
		Seo { title: app.name, description: app.description, path, image: app.og_image }

		main { class: "flex flex-1 flex-col items-center gap-4 pb-12 px-4 md:px-0",
			img {
				src: app.icon,
				alt: app.name,
				class: "size-24 mt-2 drop-shadow-md",
			}
			div { class: "flex flex-col items-center gap-1",
				h1 { class: "text-4xl font-semibold tracking-tight", "{app.name}" }
				p { class: "text-muted-foreground text-sm", "{app.description}" }
			}
			div { class: "grid grid-cols-2 gap-2",
				a {
					href: app_store_url,
					target: "_blank",
					rel: "noopener noreferrer",
					class: button::primary_lg(),
					Apple { class: "size-5" }
					"App Store"
				}
				a {
					href: github_url,
					target: "_blank",
					rel: "noopener noreferrer",
					class: button::secondary_lg(),
					GitHub { class: "size-5" }
					"GitHub"
				}
			}
			div { class: "flex w-full max-w-2xl snap-x snap-mandatory justify-start md:justify-center gap-4 overflow-x-auto px-4 pt-2 pb-6 md:px-0",
				for src in screenshots {
					div { class: "w-48 flex-none snap-center overflow-hidden rounded-2xl",
						img {
							src,
							alt: "{app.name} screenshot",
							class: "w-full scale-[1.02]",
						}
					}
				}
			}
		}
	}
}
