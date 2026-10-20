//! Petició d'informació d'una empresa: el formulari de `/empreses`.
//!
//! El navegador envia les dades al servidor de la web (`submit_lead`), i el
//! servidor les envia per correu a empresas@memenginy.cat. El cos és el que
//! es va acordar per a l'issue #9 del hub-backend
//! (`{company, name, email, phone?, sector, interests[], message?, privacy, website}`),
//! però ara el correu surt de la web i no del backend.
//!
//! `website` és el camp trampa (honeypot): invisible per a les persones; si
//! ve ple és un bot, i el servidor respon com si hagués anat bé sense enviar
//! res. La validació es fa al navegador (resposta immediata) i es repeteix
//! al servidor (la petició pot no venir del formulari).

use std::collections::{BTreeMap, HashSet};

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// Bústia on arriben les peticions.
pub const LEADS_INBOX: &str = "empresas@memenginy.cat";

// Límits de llargada.
const MAX_SHORT: usize = 200;
const MAX_EMAIL: usize = 254;
const MAX_PHONE: usize = 30;
const MAX_MESSAGE: usize = 2000;

/// Què li interessa a l'empresa. Al JSON va en minúscules (`"estand"`,
/// `"tecnodays"`...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Interest {
    Estand,
    Entrevistes,
    Patrocini,
    Tecnodays,
    Altres,
}

impl Interest {
    /// En l'ordre en què surten al formulari.
    pub const ALL: [Self; 5] = [
        Self::Estand,
        Self::Entrevistes,
        Self::Patrocini,
        Self::Tecnodays,
        Self::Altres,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Estand => "Estand",
            Self::Entrevistes => "Entrevistes 1 a 1",
            Self::Patrocini => "Patrocini",
            Self::Tecnodays => "TecnoDays",
            Self::Altres => "Altres",
        }
    }
}

/// Els camps que es mostren al formulari, per lligar-hi els errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Field {
    Company,
    Name,
    Email,
    Phone,
    Sector,
    Interests,
    Message,
    Privacy,
}

impl Field {
    /// `id` de l'element HTML (i, amb `-error`, del missatge d'error).
    pub fn id(self) -> &'static str {
        match self {
            Self::Company => "lead-company",
            Self::Name => "lead-name",
            Self::Email => "lead-email",
            Self::Phone => "lead-phone",
            Self::Sector => "lead-sector",
            Self::Interests => "lead-interests",
            Self::Message => "lead-message",
            Self::Privacy => "lead-privacy",
        }
    }
}

/// Un missatge d'error per camp.
pub type FieldErrors = BTreeMap<Field, &'static str>;

/// El que hi ha escrit al formulari, tal qual.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LeadForm {
    pub company: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub sector: String,
    /// En l'ordre de `Interest::ALL` i sense repetits.
    pub interests: Vec<Interest>,
    pub message: String,
    pub privacy: bool,
    /// Honeypot: invisible per a les persones, els bots l'omplen.
    pub website: String,
}

/// El cos de la petició: el que viatja del navegador al servidor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeadRequest {
    pub company: String,
    pub name: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    pub sector: String,
    pub interests: Vec<Interest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    pub privacy: bool,
    #[serde(default)]
    pub website: String,
}

/// Per tornar a validar al servidor amb les mateixes regles.
impl From<LeadRequest> for LeadForm {
    fn from(request: LeadRequest) -> Self {
        let mut form = Self {
            company: request.company,
            name: request.name,
            email: request.email,
            phone: request.phone.unwrap_or_default(),
            sector: request.sector,
            interests: Vec::new(),
            message: request.message.unwrap_or_default(),
            privacy: request.privacy,
            website: request.website,
        };
        // Passa per `Interest::ALL` perquè quedin ordenades i sense repetits.
        let chosen: HashSet<Interest> = request.interests.into_iter().collect();
        form.interests = Interest::ALL
            .into_iter()
            .filter(|interest| chosen.contains(interest))
            .collect();
        form
    }
}

// Només el servidor redacta el correu.
#[cfg(any(feature = "server", test))]
impl LeadRequest {
    /// Assumpte del correu: `[MEMEnginy 2027] Petició d'informació — <empresa>`.
    pub fn mail_subject(&self) -> String {
        format!("[MEMEnginy 2027] Petició d'informació — {}", self.company)
    }

    /// Cos del correu, en text pla. Cal posar `email` com a Reply-To perquè
    /// respondre el correu vagi directament a l'empresa.
    // La farà servir `send_mail` quan s'hi connecti l'SMTP.
    #[allow(dead_code)]
    pub fn mail_body(&self) -> String {
        let interests = self
            .interests
            .iter()
            .map(|interest| interest.label())
            .collect::<Vec<_>>()
            .join(", ");
        let mut body = format!(
            "Nova petició d'informació des de la web (/empreses).\n\n\
             Empresa: {}\n\
             Nom i cognoms: {}\n\
             Correu: {}\n\
             Telèfon: {}\n\
             Sector: {}\n\
             Què li interessa: {}\n",
            self.company,
            self.name,
            self.email,
            self.phone.as_deref().unwrap_or("—"),
            self.sector,
            interests,
        );
        if let Some(message) = &self.message {
            body.push_str("\nMissatge:\n");
            body.push_str(message);
            body.push('\n');
        }
        body
    }
}

impl LeadForm {
    /// Les opcions triades com a posicions dins de `Interest::ALL`, que és
    /// com les compta el `ToggleGroup` del formulari.
    pub fn interest_indices(&self) -> HashSet<usize> {
        Interest::ALL
            .iter()
            .enumerate()
            .filter(|(_, interest)| self.interests.contains(interest))
            .map(|(index, _)| index)
            .collect()
    }

    /// El contrari de `interest_indices`. Les posicions que no existeixen
    /// s'ignoren, i l'ordre queda sempre el de `Interest::ALL`.
    pub fn set_interest_indices(&mut self, indices: &HashSet<usize>) {
        self.interests = Interest::ALL
            .iter()
            .enumerate()
            .filter(|(index, _)| indices.contains(index))
            .map(|(_, &interest)| interest)
            .collect();
    }

    /// Comprova els camps i, si tot és correcte, en fa el cos de la petició
    /// (amb els espais de les vores tallats i els opcionals buits com a
    /// absents).
    pub fn validate(&self) -> Result<LeadRequest, FieldErrors> {
        let mut errors = FieldErrors::new();
        let company = required(&self.company, MAX_SHORT, Field::Company, &mut errors);
        let name = required(&self.name, MAX_SHORT, Field::Name, &mut errors);
        let sector = required(&self.sector, MAX_SHORT, Field::Sector, &mut errors);

        let email = self.email.trim();
        if email.is_empty() {
            errors.insert(Field::Email, "Escriu un correu de contacte.");
        } else if email.chars().count() > MAX_EMAIL || !looks_like_email(email) {
            errors.insert(Field::Email, "Aquest correu no sembla vàlid.");
        }

        let phone = self.phone.trim();
        if !phone.is_empty() && (phone.chars().count() > MAX_PHONE || !looks_like_phone(phone)) {
            errors.insert(Field::Phone, "Aquest telèfon no sembla vàlid.");
        }

        if self.interests.is_empty() {
            errors.insert(Field::Interests, "Tria almenys una opció.");
        }

        let message = self.message.trim();
        if message.chars().count() > MAX_MESSAGE {
            errors.insert(
                Field::Message,
                "El missatge és massa llarg (màxim 2.000 caràcters).",
            );
        }

        if !self.privacy {
            errors.insert(Field::Privacy, "Cal acceptar la política de privacitat.");
        }

        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(LeadRequest {
            company,
            name,
            email: email.to_owned(),
            phone: non_empty(phone),
            sector,
            interests: self.interests.clone(),
            message: non_empty(message),
            privacy: true,
            website: self.website.clone(),
        })
    }
}

fn required(value: &str, max: usize, field: Field, errors: &mut FieldErrors) -> String {
    let value = value.trim();
    if value.is_empty() {
        errors.insert(field, "Aquest camp és obligatori.");
    } else if value.chars().count() > max {
        errors.insert(field, "És massa llarg.");
    }
    value.to_owned()
}

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

/// Comprovació lleugera: `algo@domini.tld`, sense espais. La de debò és
/// que el correu arribi.
fn looks_like_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !email.chars().any(char::is_whitespace)
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Xifres amb els separadors habituals (`+34 93 581 10 00`, `(93) 581-1000`).
fn looks_like_phone(phone: &str) -> bool {
    let digits = phone.chars().filter(char::is_ascii_digit).count();
    (6..=15).contains(&digits)
        && phone
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')' | '.'))
}

/// Rep la petició al servidor de la web i l'envia per correu.
#[post("/api/company-leads")]
pub async fn submit_lead(lead: LeadRequest) -> Result<(), ServerFnError> {
    let lead = LeadForm::from(lead)
        .validate()
        .map_err(|_| ServerFnError::new("Dades no vàlides"))?;

    // Honeypot ple: és un bot. Responem «enviat» perquè no ho noti.
    if !lead.website.is_empty() {
        return Ok(());
    }

    server::send_mail(&lead).await.map_err(ServerFnError::new)
}

#[cfg(feature = "server")]
mod server {
    use super::{LeadRequest, LEADS_INBOX};

    /// Envia `lead` a `LEADS_INBOX`, amb `lead.mail_subject()`,
    /// `lead.mail_body()` i `Reply-To: lead.email`.
    ///
    /// PENDENT (Guillem): connectar l'SMTP i limitar els enviaments per IP.
    /// Mentre no hi sigui, falla a posta perquè el formulari mostri l'error
    /// en lloc d'un «Rebut!» sense correu.
    ///
    /// Al registre només hi va l'assumpte (el nom de l'empresa): les dades de
    /// contacte (nom, correu, telèfon, missatge) no s'han de guardar als logs.
    pub async fn send_mail(lead: &LeadRequest) -> Result<(), String> {
        dioxus::logger::tracing::warn!(
            "SMTP sense configurar; no s'ha enviat a {LEADS_INBOX}: {}",
            lead.mail_subject(),
        );
        Err("L'enviament de correus encara no està configurat".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled() -> LeadForm {
        LeadForm {
            company: "  Acme  ".into(),
            name: "Anna Puig".into(),
            email: "anna@acme.cat".into(),
            sector: "Consultoria".into(),
            interests: vec![Interest::Estand],
            privacy: true,
            ..LeadForm::default()
        }
    }

    #[test]
    fn valid_form_matches_the_contract() {
        let mut form = filled();
        form.set_interest_indices(&HashSet::from([3, 1, 0]));
        let json = serde_json::to_value(form.validate().unwrap()).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "company": "Acme",
                "name": "Anna Puig",
                "email": "anna@acme.cat",
                "sector": "Consultoria",
                "interests": ["estand", "entrevistes", "tecnodays"],
                "privacy": true,
                "website": ""
            })
        );
    }

    #[test]
    fn optional_fields_are_sent_when_filled() {
        let mut form = filled();
        form.phone = " +34 93 581 10 00 ".into();
        form.message = "Hola".into();
        let request = form.validate().unwrap();
        assert_eq!(request.phone.as_deref(), Some("+34 93 581 10 00"));
        assert_eq!(request.message.as_deref(), Some("Hola"));
    }

    #[test]
    fn empty_form_flags_every_required_field() {
        let errors = LeadForm::default().validate().unwrap_err();
        let fields: Vec<_> = errors.keys().copied().collect();
        assert_eq!(
            fields,
            [
                Field::Company,
                Field::Name,
                Field::Email,
                Field::Sector,
                Field::Interests,
                Field::Privacy
            ]
        );
    }

    #[test]
    fn whitespace_only_counts_as_empty() {
        let mut form = filled();
        form.company = "   ".into();
        assert!(form.validate().unwrap_err().contains_key(&Field::Company));
    }

    #[test]
    fn email_and_phone_checks() {
        for bad in [
            "anna",
            "anna@",
            "@acme.cat",
            "anna@acme",
            "an na@acme.cat",
            "a@b@c.cat",
            "a@.cat",
        ] {
            assert!(!looks_like_email(bad), "{bad}");
        }
        assert!(looks_like_email("anna.puig+meme@acme.co.uk"));
        for bad in ["123", "93 581 10 00 ext 2", "abc12345678"] {
            assert!(!looks_like_phone(bad), "{bad}");
        }
        assert!(looks_like_phone("(93) 581-1000"));
    }

    #[test]
    fn interest_indices_round_trip_in_order() {
        let mut form = LeadForm::default();
        form.set_interest_indices(&HashSet::from([4, 0, 99]));
        assert_eq!(form.interests, [Interest::Estand, Interest::Altres]);
        assert_eq!(form.interest_indices(), HashSet::from([0, 4]));
        form.set_interest_indices(&HashSet::new());
        assert!(form.interests.is_empty());
    }

    #[test]
    fn honeypot_is_sent_untouched() {
        let mut form = filled();
        form.website = "http://spam".into();
        assert_eq!(form.validate().unwrap().website, "http://spam");
    }

    #[test]
    fn server_revalidation_round_trips() {
        let request = filled().validate().unwrap();
        let again = LeadForm::from(request.clone()).validate().unwrap();
        assert_eq!(again, request);
    }

    #[test]
    fn request_without_optional_fields_deserializes() {
        let request: LeadRequest = serde_json::from_str(
            r#"{"company":"Acme","name":"Anna","email":"anna@acme.cat","sector":"S",
                "interests":["altres","estand","estand"],"privacy":true}"#,
        )
        .unwrap();
        assert_eq!(request.phone, None);
        assert_eq!(request.website, "");
        // Al servidor queden ordenades i sense repetits.
        let form = LeadForm::from(request);
        assert_eq!(form.interests, [Interest::Estand, Interest::Altres]);
    }

    #[test]
    fn request_without_privacy_is_rejected_on_the_server() {
        let mut request = filled().validate().unwrap();
        request.privacy = false;
        let errors = LeadForm::from(request).validate().unwrap_err();
        assert!(errors.contains_key(&Field::Privacy));
    }

    #[test]
    fn mail_subject_and_body() {
        let mut form = filled();
        form.set_interest_indices(&HashSet::from([0, 3]));
        form.message = "Hola!".into();
        let request = form.validate().unwrap();
        assert_eq!(
            request.mail_subject(),
            "[MEMEnginy 2027] Petició d'informació — Acme"
        );
        let body = request.mail_body();
        assert!(body.contains("Empresa: Acme\n"));
        assert!(body.contains("Telèfon: —\n"));
        assert!(body.contains("Què li interessa: Estand, TecnoDays\n"));
        assert!(body.ends_with("Missatge:\nHola!\n"));
    }
}
