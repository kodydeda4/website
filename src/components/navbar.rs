use crate::apps::APPS;
use crate::components::button;
use crate::components::icons::{Copy, GitHub};
use crate::Route;
use dioxus::prelude::*;

const AVATAR: &str = "/images/kody/avatar-profile.webp";

#[component]
pub fn Navbar() -> Element {
	let route = use_route::<Route>();
	let mut menu_open = use_signal(|| false);
	let on_home = route == Route::Home {};

	rsx! {
		header { class: "relative mx-auto flex w-full max-w-3xl items-center justify-between gap-2 px-6 py-4 sm:grid sm:grid-cols-[1fr_auto_1fr] sm:gap-4 md:pt-6",
			div { class: "flex items-center gap-3",
				Link {
					to: Route::Home {},
					class: "-ml-3 flex items-center gap-2 whitespace-nowrap rounded-full px-3 py-2 text-sm font-semibold transition-colors hover:bg-muted hover:text-foreground",
					img {
						src: AVATAR,
						alt: "Kody Deda",
						class: "size-7 rounded-full object-cover",
					}
					span { "Kody Deda" }
				}
			}

			if !on_home {
				// z-50: the translate makes this a stacking context, so the dropdown's own
				// z-index only applies inside it; without this, later page content with
				// filters (drop-shadow) paints over the menu.
				div { class: "absolute left-1/2 top-1/2 z-50 -translate-x-1/2 -translate-y-1/2 sm:hidden",
					button {
						r#type: "button",
						aria_expanded: menu_open(),
						class: button::ghost(
							"h-8 gap-1.5 rounded-full px-3 text-muted-foreground aria-expanded:bg-muted",
						),
						onclick: move |_| menu_open.toggle(),
						Copy { class: "size-4" }
						"Apps"
					}
					if menu_open() {
						div {
							class: "fixed inset-0 z-40",
							onclick: move |_| menu_open.set(false),
						}
						div { class: "absolute left-1/2 top-full z-50 mt-2 w-48 -translate-x-1/2 rounded-xl bg-subtle p-1 text-foreground shadow-lg shadow-black/20",
							for app in APPS {
								Link {
									to: app.route,
									class: "flex items-center gap-2 rounded-lg px-2 py-1.5 text-sm transition hover:bg-muted",
									onclick: move |_| menu_open.set(false),
									img {
										src: app.icon,
										alt: "",
										class: "size-5 object-cover drop-shadow-sm",
									}
									"{app.name}"
								}
							}
						}
					}
				}

				nav { class: "hidden sm:grid sm:grid-cols-3 sm:gap-0.5",
					for app in APPS {
						Link {
							class: button::ghost(
								if route == app.route {
									"h-auto w-full rounded-full px-3 py-2 bg-muted"
								} else {
									"h-auto w-full rounded-full px-3 py-2"
								},
							),
							to: app.route,
							img {
								src: app.icon,
								alt: "",
								class: "size-5 object-cover drop-shadow-sm",
							}
							span { "{app.nav_label}" }
						}
					}
				}
			}

			div { class: "flex items-center justify-end sm:col-start-3",
				a {
					href: "https://github.com/kodydeda4",
					target: "_blank",
					rel: "noopener noreferrer",
					aria_label: "GitHub",
					class: button::ghost("size-9 rounded-full"),
					GitHub { class: "size-5" }
				}
			}
		}
	}
}
