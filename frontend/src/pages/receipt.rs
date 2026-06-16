//! Receipt-splitting flow (upload -> parse -> review -> commit).
//! After commit, returns to the budget home (/). The design doc's connected flow (FE-02->03->04->register).

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::line_item_review::LineItemReview;
use crate::components::parsing_state::ParsingState;
use crate::components::receipt_upload::ReceiptUpload;
use crate::components::sidebar::Sidebar;

#[derive(Clone)]
enum Step {
    Upload,
    Parsing(String),
    Review(String),
}

#[component]
pub fn ReceiptPage() -> impl IntoView {
    let step = RwSignal::new(Step::Upload);
    let go_home = RwSignal::new(false);

    let navigate = use_navigate();
    Effect::new(move |_| {
        if go_home.get() {
            navigate("/", Default::default());
        }
    });

    let on_uploaded = Callback::new(move |rid: String| step.set(Step::Parsing(rid)));
    let on_done = Callback::new(move |rid: String| step.set(Step::Review(rid)));
    let on_committed = Callback::new(move |_: ()| go_home.set(true));

    view! {
        <div style="display:flex; height:100vh; overflow:hidden; color:var(--text);">
            <Sidebar active="Receipts"/>
            <div class="app-scroll" style="flex:1; min-width:0; display:flex; flex-direction:column; background:var(--surface); overflow-y:auto;">
                {move || match step.get() {
                    Step::Upload => view! { <ReceiptUpload on_uploaded=on_uploaded/> }.into_any(),
                    Step::Parsing(rid) => view! { <ParsingState receipt_id=rid on_done=on_done/> }.into_any(),
                    Step::Review(rid) => view! { <LineItemReview receipt_id=rid on_committed=on_committed/> }.into_any(),
                }}
            </div>
        </div>
    }
}
