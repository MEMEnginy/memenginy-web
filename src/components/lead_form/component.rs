use std::collections::HashSet;

use dioxus::prelude::*;
use dioxus_primitives::checkbox::CheckboxState;

use crate::components::{
    button::{Button, ButtonSize},
    checkbox::Checkbox,
    input::Input,
    label::Label,
    textarea::Textarea,
    toggle_group::{ToggleGroup, ToggleItem},
};
use crate::data::company_lead::{submit_lead, Field, FieldErrors, Interest, LeadForm, LEADS_INBOX};

const LEAD_FORM_STYLE: Asset = asset!("/assets/styles/lead-form.scss");

/// Política de privacitat enllaçada a la casella. De moment, la mateixa
/// pàgina de protecció de dades de la UAB que enllaça el peu de pàgina;
/// pendent que l'Albert confirmi quina ha de ser.
const PRIVACY_URL: &str =
    "https://www.uab.cat/web/la-uab/itineraris/proteccio-de-dades-1345668257177.html";

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Editing,
    Sending,
    Sent,
    /// Missatge general sota el botó.
    Failed(&'static str),
}

const MSG_INVALID: &str = "Revisa els camps marcats.";
const MSG_OTHER: &str =
    "No s'ha pogut enviar. Torna-ho a provar o escriu-nos a empresas@memenginy.cat.";

/// Formulari de petició d'informació per a empreses, fet amb els components
/// de dioxus-components (`Input`, `ToggleGroup`, `Checkbox`...). Envia les
/// dades al servidor de la web (`data::company_lead::submit_lead`), que les fa
/// arribar per correu, i si van bé es substitueix pel missatge de confirmació.
#[component]
pub fn LeadFormSection() -> Element {
    let mut form = use_signal(LeadForm::default);
    let mut errors = use_signal(FieldErrors::new);
    let mut status = use_signal(|| Status::Editing);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if status() == Status::Sending {
            return;
        }
        let request = match form.read().validate() {
            Ok(request) => request,
            Err(found) => {
                errors.set(found);
                status.set(Status::Failed(MSG_INVALID));
                return;
            }
        };
        errors.set(FieldErrors::new());
        status.set(Status::Sending);
        spawn(async move {
            match submit_lead(request).await {
                Ok(()) => status.set(Status::Sent),
                Err(_) => status.set(Status::Failed(MSG_OTHER)),
            }
        });
    };

    // Escriu un camp i n'esborra l'error: qui el corregeix no ha de veure
    // el missatge fins que torni a enviar.
    let mut edit = move |field: Field, apply: &dyn Fn(&mut LeadForm)| {
        apply(&mut form.write());
        errors.write().remove(&field);
    };

    if status() == Status::Sent {
        return rsx! {
            document::Stylesheet { href: LEAD_FORM_STYLE }
            div { class: "lead-form lead-form--sent", role: "status",
                p { class: "lead-form__sent-title", "Rebut!" }
                p {
                    "Et passem el dossier de la 13a edició i et contactem des de "
                    a { href: "mailto:{LEADS_INBOX}", {LEADS_INBOX} }
                    "."
                }
            }
        };
    }

    let sending = status() == Status::Sending;
    let values = form.read().clone();
    let pressed = values.interest_indices();
    let error = |field: Field| errors.read().get(&field).copied();
    let privacy_state = if values.privacy {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };

    rsx! {
        document::Stylesheet { href: LEAD_FORM_STYLE }
        form {
            class: "lead-form",
            novalidate: true,
            aria_busy: sending,
            onsubmit: submit,

            div { class: "lead-form__grid",
                TextField {
                    field: Field::Company,
                    label: "Empresa",
                    autocomplete: "organization",
                    placeholder: "Agencia Espacial Europea",
                    value: values.company,
                    error: error(Field::Company),
                    oninput: move |v: String| edit(Field::Company, &|f| f.company = v.clone()),
                }
                TextField {
                    field: Field::Name,
                    label: "Nom i cognoms",
                    autocomplete: "name",
                    placeholder: "Sara García Alonso",
                    value: values.name,
                    error: error(Field::Name),
                    oninput: move |v: String| edit(Field::Name, &|f| f.name = v.clone()),
                }
                TextField {
                    field: Field::Email,
                    label: "Correu",
                    kind: "email",
                    autocomplete: "email",
                    placeholder: "Sara.García@esa.eu",
                    value: values.email,
                    error: error(Field::Email),
                    oninput: move |v: String| edit(Field::Email, &|f| f.email = v.clone()),
                }
                TextField {
                    field: Field::Phone,
                    label: "Telèfon",
                    placeholder: "644 18 03 27",
                    optional: true,
                    kind: "tel",
                    autocomplete: "tel",
                    value: values.phone,
                    error: error(Field::Phone),
                    oninput: move |v: String| edit(Field::Phone, &|f| f.phone = v.clone()),
                }
                TextField {
                    field: Field::Sector,
                    label: "Sector",
                    placeholder: "Consultoria, automoció, energia...",
                    wide: true,
                    value: values.sector,
                    error: error(Field::Sector),
                    oninput: move |v: String| edit(Field::Sector, &|f| f.sector = v.clone()),
                }
            }

            // Un `fieldset` amb `legend` perquè els lectors de pantalla
            // anunciïn la pregunta en entrar al grup de botons.
            fieldset {
                class: "lead-form__field lead-form__interests",
                aria_invalid: error(Field::Interests).is_some(),
                aria_describedby: error(Field::Interests).map(|_| error_id(Field::Interests)),
                legend { class: "lead-form__legend", "Què t'interessa?" }
                ToggleGroup {
                    allow_multiple_pressed: true,
                    horizontal: true,
                    pressed: Some(pressed),
                    on_pressed_change: move |pressed: HashSet<usize>| {
                        edit(Field::Interests, &|f| f.set_interest_indices(&pressed))
                    },
                    for (index , interest) in Interest::ALL.into_iter().enumerate() {
                        ToggleItem { key: "{index}", index, {interest.label()} }
                    }
                }
                ErrorText { field: Field::Interests, error: error(Field::Interests) }
            }

            div { class: "lead-form__field",
                Label { html_for: Field::Message.id(),
                    "Vols explicar-nos alguna cosa més? "
                    span { class: "lead-form__optional", "(opcional)" }
                }
                Textarea {
                    id: Field::Message.id(),
                    name: "message",
                    rows: 4,
                    maxlength: 2000,
                    value: values.message,
                    placeholder: "M'agradaria saber si...",
                    aria_invalid: error(Field::Message).is_some(),
                    aria_describedby: error(Field::Message).map(|_| error_id(Field::Message)),
                    oninput: move |e: FormEvent| edit(Field::Message, &|f| f.message = e.value()),
                }
                ErrorText { field: Field::Message, error: error(Field::Message) }
            }

            // Honeypot: fora de la pantalla i fora del tabulador. Les persones
            // no el veuen; els bots que omplen tots els camps, sí. És un
            // `input` normal a posta: no ha de semblar res especial.
            div { class: "lead-form__trap", aria_hidden: true,
                label { r#for: "lead-website", "No omplis aquest camp" }
                input {
                    id: "lead-website",
                    name: "website",
                    r#type: "text",
                    tabindex: -1,
                    autocomplete: "off",
                    value: values.website,
                    oninput: move |e| form.write().website = e.value(),
                }
            }

            div { class: "lead-form__field",
                div { class: "lead-form__check",
                    Checkbox {
                        id: Field::Privacy.id(),
                        name: "privacy",
                        checked: Some(privacy_state),
                        aria_invalid: error(Field::Privacy).is_some(),
                        aria_describedby: error(Field::Privacy).map(|_| error_id(Field::Privacy)),
                        on_checked_change: move |state: CheckboxState| {
                            edit(Field::Privacy, &|f| f.privacy = bool::from(state))
                        },
                    }
                    Label { html_for: Field::Privacy.id(),
                        "He llegit i accepto la "
                        a {
                            href: PRIVACY_URL,
                            target: "_blank",
                            rel: "noopener",
                            "política de privacitat"
                        }
                        "."
                    }
                }
                ErrorText { field: Field::Privacy, error: error(Field::Privacy) }
            }

            div { class: "lead-form__actions",
                Button {
                    r#type: "submit",
                    size: ButtonSize::Lg,
                    class: "lead-form__submit",
                    disabled: sending,
                    if sending {
                        "Enviant…"
                    } else {
                        "Vull més informació"
                    }
                }
                p { class: "lead-form__status", role: "alert",
                    if let Status::Failed(message) = status() {
                        {message}
                    }
                }
            }
        }
    }
}

fn error_id(field: Field) -> String {
    format!("{}-error", field.id())
}

#[component]
fn TextField(
    field: Field,
    label: &'static str,
    value: String,
    error: Option<&'static str>,
    oninput: EventHandler<String>,
    #[props(default = "text")] kind: &'static str,
    #[props(default)] autocomplete: &'static str,
    #[props(default)] placeholder: &'static str,
    #[props(default)] optional: bool,
    /// Ocupa tota l'amplada de la graella.
    #[props(default)]
    wide: bool,
) -> Element {
    rsx! {
        div { class: if wide { "lead-form__field lead-form__field--wide" } else { "lead-form__field" },
            Label { html_for: field.id(),
                {label}
                if optional {
                    " "
                    span { class: "lead-form__optional", "(opcional)" }
                }
            }
            Input {
                id: field.id(),
                name: field.id().trim_start_matches("lead-"),
                r#type: kind,
                autocomplete,
                placeholder,
                required: !optional,
                value,
                aria_invalid: error.is_some(),
                aria_describedby: error.map(|_| error_id(field)),
                oninput: move |e: FormEvent| oninput.call(e.value()),
            }
            ErrorText { field, error }
        }
    }
}

#[component]
fn ErrorText(field: Field, error: Option<&'static str>) -> Element {
    rsx! {
        if let Some(message) = error {
            p { class: "lead-form__error", id: error_id(field), {message} }
        }
    }
}
