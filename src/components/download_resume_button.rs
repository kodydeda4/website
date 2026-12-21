use crate::components::button;
use crate::components::icons::{Download, Loader};
use dioxus::prelude::*;

const RESUME_URL: &str =
	"https://raw.githubusercontent.com/kodydeda4/resume/main/main/resume-kody-deda.pdf";

#[component]
pub fn DownloadResumeButton() -> Element {
	let mut loading = use_signal(|| false);

	let download = move |_| async move {
		if loading() {
			return;
		}
		loading.set(true);
		let _ = document::eval(&format!(
			r#"
            try {{
              const res = await fetch("{RESUME_URL}");
              const blob = await res.blob();
              const url = URL.createObjectURL(blob);
              const a = document.createElement("a");
              a.href = url;
              a.download = "resume-kody-deda.pdf";
              document.body.appendChild(a);
              a.click();
              a.remove();
              URL.revokeObjectURL(url);
            }} catch (e) {{}}
            return true;
            "#
		))
		.join::<bool>()
		.await;
		loading.set(false);
	};

	rsx! {
		button {
			r#type: "button",
			class: "{button::primary_lg()} w-auto! gap-2",
			disabled: loading(),
			onclick: download,
			if loading() {
				Loader { class: "size-5 animate-spin" }
			} else {
				Download { class: "size-5" }
			}
			"Download Resume"
		}
	}
}
