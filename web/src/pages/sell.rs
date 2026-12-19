use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;
use web_sys::{File, HtmlInputElement};

use crate::api::{ApiError, create_product_request, upload_product_image_request};
use crate::auth::Auth;

const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

#[derive(Clone)]
struct SelectedImage {
    name: String,
    mime_type: String,
    bytes: Vec<u8>,
}

#[component]
pub fn SellPage() -> impl IntoView {
    let auth = expect_context::<Auth>();
    let navigate = use_navigate();

    let name = RwSignal::new(String::new());
    let description = RwSignal::new(String::new());
    let price_input = RwSignal::new(String::new());
    let selected_image = RwSignal::new(None::<SelectedImage>);
    let submitting = RwSignal::new(false);
    let message = RwSignal::new(None::<String>);
    let success = RwSignal::new(None::<String>);
    let needs_login = RwSignal::new(false);
    let file_input = NodeRef::<leptos::html::Input>::new();

    Effect::new(move |_| {
        if needs_login.get() {
            auth.clear();
            navigate("/login?next=%2Fsell", Default::default());
        }
    });

    let on_file = move |ev: leptos::ev::Event| {
        message.set(None);
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else {
            selected_image.set(None);
            return;
        };
        let Some(file): Option<File> = files.get(0) else {
            selected_image.set(None);
            return;
        };

        let file_name = file.name();
        let mime_type = file.type_();

        spawn_local(async move {
            let promise = file.array_buffer();
            match wasm_bindgen_futures::JsFuture::from(promise).await {
                Ok(buf) => {
                    let array = js_sys::Uint8Array::new(&buf);
                    let mut bytes = vec![0u8; array.length() as usize];
                    array.copy_to(&mut bytes[..]);

                    if bytes.len() > MAX_IMAGE_BYTES {
                        message.set(Some("Image is over 5 MB".to_string()));
                        selected_image.set(None);
                        input.set_value("");
                        return;
                    }

                    selected_image.set(Some(SelectedImage {
                        name: file_name,
                        mime_type,
                        bytes,
                    }));
                }
                Err(_) => message.set(Some("Could not read file".to_string())),
            }
        });
    };

    let clear_form = move || {
        name.set(String::new());
        description.set(String::new());
        price_input.set(String::new());
        selected_image.set(None);
        if let Some(input) = file_input.get_untracked() {
            input.set_value("");
        }
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        message.set(None);
        success.set(None);

        let Some(token) = auth.token_untracked() else {
            needs_login.set(true);
            return;
        };

        let prod_name = name.get_untracked().trim().to_string();
        let raw_desc = description.get_untracked().trim().to_string();
        let prod_desc = if raw_desc.is_empty() {
            None
        } else {
            Some(raw_desc)
        };

        let Ok(price) = price_input.get_untracked().trim().parse::<i64>() else {
            message.set(Some("Enter a valid price".to_string()));
            return;
        };
        if prod_name.is_empty() || price < 0 {
            message.set(Some(
                "Name is required and price must be 0 or more".to_string(),
            ));
            return;
        }

        let img = selected_image.get_untracked();
        submitting.set(true);

        spawn_local(async move {
            match create_product_request(&token, prod_name, prod_desc, price).await {
                Ok(product_id) => {
                    if let Some(img) = img {
                        match upload_product_image_request(
                            &token,
                            product_id,
                            &img.name,
                            &img.mime_type,
                            img.bytes,
                        )
                        .await
                        {
                            Ok(()) => {
                                clear_form();
                                success
                                    .set(Some(format!("Listed product #{product_id} with image.")));
                            }
                            Err(ApiError::Unauthorized) => needs_login.set(true),
                            Err(ApiError::Failed(m)) => {
                                message.set(Some(format!(
                                    "Product #{product_id} created, but image upload failed: {m}"
                                )));
                            }
                        }
                    } else {
                        clear_form();
                        success.set(Some(format!("Listed product #{product_id}.")));
                    }
                }
                Err(ApiError::Unauthorized) => needs_login.set(true),
                Err(ApiError::Failed(m)) => message.set(Some(m)),
            }
            submitting.set(false);
        });
    };

    view! {
        <section class="page seller-page">
            <header class="page-heading seller-heading">
                <p class="hero-kicker">"YOUR SHOP STARTS HERE"</p>
                <h2>"Bring your good things to Luxeora"</h2>
                <p class="muted">"A thoughtful listing helps the right person find what they’re looking for. You can update or remove it any time."</p>
            </header>
            <div class="seller-steps" aria-label="Listing steps">
                <span class="seller-step active"><b>"1"</b>" Add the details"</span>
                <span class="seller-step"><b>"2"</b>" Publish your listing"</span>
                <span class="seller-step"><b>"3"</b>" Connect with buyers"</span>
            </div>
            {move || message.get().map(|m| view! { <p class="error" role="alert">{m}</p> })}
            {move || success.get().map(|s| view! {
                <section class="checkout-success" role="status">
                    <span class="auth-icon" aria-hidden="true">"✓"</span>
                    <div>
                        <strong>"Your listing is live"</strong>
                        <p>{s}</p>
                        <A href="/listings">"Manage your listings →"</A>
                    </div>
                </section>
            })}

            <div class="sell-layout">
                <form class="sell-form" on:submit=on_submit>
                    <div class="sell-form-heading">
                        <h3>"Tell us about your item"</h3>
                        <p class="muted">"Clear, honest details help buyers shop with confidence."</p>
                    </div>
                    <fieldset class="sell-fields" prop:disabled=move || submitting.get()>
                        <label>
                            "Listing title"
                            <input
                                type="text"
                                maxlength="120"
                                placeholder="e.g. Handwoven market basket"
                                prop:value=move || name.get()
                                on:input=move |ev| name.set(event_target_value(&ev))
                                required
                            />
                            <small>"Keep it specific and easy to understand."</small>
                        </label>
                        <label>
                            "Description"
                            <textarea
                                rows="4"
                                maxlength="2000"
                                placeholder="Share the condition, materials, size, or details a buyer would want to know."
                                prop:value=move || description.get()
                                on:input=move |ev| description.set(event_target_value(&ev))
                            ></textarea>
                        </label>
                        <label>
                            "Your price"
                            <div class="price-input">
                                <span>"MWK"</span>
                                <input
                                    type="number"
                                    min="0"
                                    step="1"
                                    inputmode="numeric"
                                    placeholder="0"
                                    prop:value=move || price_input.get()
                                    on:input=move |ev| price_input.set(event_target_value(&ev))
                                    required
                                />
                            </div>
                            <small>"Buyers can message you if they’d like to discuss the price."</small>
                        </label>
                        <label class="upload-field">
                            "Add a photo " <span class="muted">"(optional, up to 5 MB)"</span>
                            <input
                                node_ref=file_input
                                type="file"
                                accept="image/jpeg,image/png,image/webp"
                                on:change=on_file
                            />
                            <small>"Use a clear JPEG, PNG, or WebP photo. You can add or change photos from My listings."</small>
                        </label>
                        {move || selected_image.get().map(|image| view! {
                            <p class="selected-file">"Photo ready: " {image.name}</p>
                        })}
                        <button class="btn solid" type="submit" disabled=move || submitting.get()>
                            {move || if submitting.get() { "Publishing your listing…" } else { "Publish listing" }}
                        </button>
                    </fieldset>
                </form>
                <aside class="seller-note">
                    <span class="auth-icon" aria-hidden="true">"♡"</span>
                    <h3>"A good first impression"</h3>
                    <p>"Use a clear title, describe the item honestly, and set a price you’re comfortable discussing."</p>
                    <ul>
                        <li>"Your listing appears in the marketplace after publishing."</li>
                        <li>"Buyers can message you before ordering."</li>
                        <li>"Orders and buyer contact details appear in Sales."</li>
                    </ul>
                    <p class="muted small">"Luxeora doesn’t take payment in-app yet. Arrange payment and delivery directly with the buyer."</p>
                </aside>
            </div>
        </section>
    }
}
