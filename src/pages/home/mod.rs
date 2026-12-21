use crate::apps::APPS;
use crate::components::icons::{GitHub, LinkedIn};
use crate::components::{DownloadResumeButton, Seo};
use dioxus::prelude::*;

const AVATAR_HERO: &str = "/images/kody/avatar-hero.webp";
const AVATAR_PROFILE: &str = "/images/kody/avatar-profile.webp";
const WILMINGTON_IO: &str = "/images/kody/wilmington-io.webp";

// Expo's card colours: subtle fill at rest, element fill on hover.
const SOCIAL_LINK: &str = "flex h-9 items-center justify-center gap-2 rounded-full bg-subtle px-4 text-sm font-medium text-foreground transition hover:bg-muted active:scale-98";

#[component]
pub fn Home() -> Element {
	rsx! {
		Seo {
			title: "Kody Deda - Senior iOS Developer",
			og_title: "Kody Deda",
			description: "Senior iOS Developer from Wilmington, NC",
			path: "",
		}

		main { class: "flex flex-1 flex-col items-center gap-6 px-4 pt-2 pb-12",
			div { class: "relative",
				img {
					src: AVATAR_HERO,
					alt: "",
					class: "w-72 aspect-video object-cover rounded-2xl",
				}
				img {
					src: AVATAR_PROFILE,
					alt: "Kody Deda",
					class: "absolute -bottom-8 left-1/2 -translate-x-1/2 size-20 rounded-full object-cover ring-4 ring-background",
				}
			}
			div { class: "flex flex-col items-center gap-2 mt-4",
				h1 { class: "text-4xl font-semibold tracking-tight", "Hey, I'm Kody Deda." }
				p { class: "text-muted-foreground text-base", "\u{F8FF} Senior iOS Developer" }
			}
			p { class: "-mt-4 text-sm text-muted-foreground max-w-sm text-center leading-relaxed",
				"iOS Developer • Keyboard Collector • Vim Enthusiast "
				span { class: "whitespace-nowrap", "Point Free Fan" }
				" • Wilmington IO Supporter"
			}
			div { class: "grid grid-cols-3 gap-2",
				a {
					href: "https://github.com/kodydeda4",
					target: "_blank",
					rel: "noopener noreferrer",
					class: SOCIAL_LINK,
					GitHub { class: "size-4" }
					"GitHub"
				}
				a {
					href: "https://www.linkedin.com/in/kodydeda4/",
					target: "_blank",
					rel: "noopener noreferrer",
					class: SOCIAL_LINK,
					LinkedIn { class: "size-4" }
					"LinkedIn"
				}
				a {
					href: "https://wilmingtonio.org",
					target: "_blank",
					rel: "noopener noreferrer",
					class: SOCIAL_LINK,
					img {
						src: WILMINGTON_IO,
						alt: "",
						class: "size-4 rounded-full object-cover",
					}
					"wilmington.io"
				}
			}
			DownloadResumeButton {}

			h2 { class: "text-3xl font-bold tracking-tight w-full max-w-xl mt-4", "My Apps" }
			div { class: "flex flex-col gap-2 w-full max-w-xl",
				for app in APPS {
					Link {
						to: app.route,
						// Same as the social links: subtle fill, element fill on hover.
						class: "flex items-center gap-4 rounded-2xl bg-subtle p-4 transition hover:bg-muted active:scale-98",
						img {
							src: app.icon,
							alt: app.name,
							class: "size-12 object-cover drop-shadow-sm",
						}
						div {
							p { class: "font-semibold text-sm", "{app.name}" }
							p { class: "text-muted-foreground text-sm", "{app.description}" }
						}
					}
				}
			}
		}
	}
}
