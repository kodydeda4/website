mod copy_button;
mod hero_video;

use copy_button::CopyButton;
use hero_video::HeroVideo;

use crate::apps::APPS;
use crate::components::icons::Apple;
use crate::components::{button, Seo};
use dioxus::prelude::*;

const LATEST_RELEASE_URL: &str = "https://github.com/kodydeda4/redfin/releases/latest";

#[component]
pub fn Redfin() -> Element {
	let app = APPS[0].clone();
	let mut version = use_signal(|| "—".to_string());
	let mut download_url = use_signal(|| LATEST_RELEASE_URL.to_string());

	use_effect(move || {
		spawn(async move {
			let release = document::eval(
                r#"
                try {
                  const res = await fetch("https://api.github.com/repos/kodydeda4/redfin/releases/latest", {
                    headers: { Accept: "application/vnd.github+json" },
                  });
                  if (!res.ok) return null;
                  const release = await res.json();
                  const zip = (release.assets || []).find((a) => a.name === "Redfin.zip");
                  return [release.tag_name, zip ? zip.browser_download_url : null];
                } catch (e) {
                  return null;
                }
                "#,
            )
            .join::<Option<(Option<String>, Option<String>)>>()
            .await;

			if let Ok(Some((tag, url))) = release {
				if let Some(tag) = tag {
					version.set(tag);
				}
				if let Some(url) = url {
					download_url.set(url);
				}
			}
		});
	});

	rsx! {
		Seo { title: app.name, description: app.description, path: "/redfin", image: app.og_image }

		main { class: "flex flex-1 flex-col items-center gap-4 pb-12 px-4 md:px-0",
			HeroVideo {}
			img {
				src: app.icon,
				alt: app.name,
				class: "size-28 drop-shadow-md",
			}
			div { class: "flex flex-col items-center gap-4 text-center",
				h1 { class: "text-5xl font-bold tracking-tight", "Redfin" }
				p { class: "max-w-md text-2xl font-bold leading-snug",
					"The native Jellyfin music player."
                }
				p { class: "max-w-md leading-relaxed text-muted-foreground",
					"Redfin brings your Jellyfin music library to the desktop — a fast, native way to browse and play your music on macOS."
                }
			}
			div { class: "grid w-full max-w-sm grid-cols-1 gap-3",
				a {
					href: download_url,
					download: "",
					class: button::primary_lg(),
					Apple { class: "size-5" }
					"Download for macOS"
                }
				CopyButton {}
			}
			a {
				href: "https://github.com/kodydeda4/redfin",
				target: "_blank",
				rel: "noopener noreferrer",
				class: "text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline",
				"{version} · Github"
			}
		}
	}
}
