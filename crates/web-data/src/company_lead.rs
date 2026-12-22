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

use std::{
    collections::{BTreeMap, HashSet},
    fmt::{self, Display},
};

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
    // Cap caràcter que, escrit tal qual a la capçalera `To:`/`Reply-To:`,
    // pugui afegir-hi destinataris (`<`, `>`, `,`, `;`...).
    !local.is_empty()
        && !email
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "<>(),;:\\\"[]".contains(c))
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

    if let Err(e) = server::send_mail(&lead).await {
        dioxus::logger::tracing::warn!("Error sending mail for {lead}:\n{e}");
        return Err(ServerFnError::new("Error sending mail!"));
    }
    Ok(())
}

#[cfg(feature = "server")]
mod server {
    use std::{
        env::{self, VarError},
        error::Error,
        fmt::Display,
        sync::{LazyLock, Mutex},
        time::{Duration, Instant},
    };

    use mail_send::{
        mail_builder::{headers::text::Text, MessageBuilder},
        Credentials, SmtpClientBuilder,
    };

    use super::{one_line, LeadRequest};

    /// Cap i peu del correu en HTML. Els clients de correu no carreguen fulls
    /// d'estils externs, així que l'estil va dins del propi missatge, amb la
    /// paleta i la targeta de la web (`main.scss`, `lead-form.scss`). Només
    /// hi ha propietats que els clients de correu accepten: res de
    /// `background-clip` ni de variables CSS.
    const HTML_HEAD: &str = r#"<!DOCTYPE html>
<html lang="ca">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light">
<style>
  body { margin: 0; padding: 1.5rem 1rem; background: #ffffff; color: #666666;
         font-family: 'Nunito', 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
         font-size: 16px; line-height: 1.7; }
  .card { max-width: 560px; margin: 0 auto; overflow: hidden; background: #ffffff;
          border: 1px solid #eeeeee; border-radius: 12px; }
  .stripe { height: 5px; background-color: #4499ff;
            background-image: linear-gradient(90deg, #dd00ff, #4499ff, #00ddff); }
  .content { padding: 1.5rem 1.75rem 1.25rem; }
  h1 { margin: 0 0 1rem; color: #9944ff; font-size: 1.6rem; font-weight: 800; line-height: 1.25; }
  h2 { margin: 1.75rem 0 0.75rem; color: #222222; font-size: 1.25rem; font-weight: 800; line-height: 1.25; }
  p { margin: 0 0 1rem; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { margin: 0; padding: 0.55rem 0; border-bottom: 1px solid #eeeeee; }
  li:last-child { border-bottom: 0; }
  strong { color: #222222; font-weight: 700; }
  blockquote { margin: 0 0 1rem; padding: 0.9rem 1.25rem; color: #222222;
               background: #f6f0ff; border-left: 4px solid #9944ff;
               border-radius: 0 12px 12px 0; }
  blockquote p:last-child { margin-bottom: 0; }
  a { color: #9944ff; font-weight: 600; text-decoration: none; }
</style>
</head>
<body>
<div class="card">
<div class="stripe"></div>
<div class="content">
"#;
    const HTML_TAIL: &str = "</div>\n</div>\n</body>\n</html>\n";

    /// Posa el HTML que ha generat el markdown dins del document de correu.
    fn html_page(body: &str) -> String {
        [HTML_HEAD, body, HTML_TAIL].concat()
    }

    struct HourlyLimiter {
        epoch: Instant,
        n: u32,
    }

    static RATE_LIMIT: LazyLock<Mutex<HourlyLimiter>> =
        LazyLock::new(|| Mutex::new(HourlyLimiter::new()));
    static MAIL_CONFIG: LazyLock<Result<(String, String), VarError>> =
        LazyLock::new(|| Ok((env::var("FORM_USER")?, env::var("FORM_PASS")?)));

    fn get_mail() -> Result<(&'static str, &'static str), VarError> {
        let (user, pass) = MAIL_CONFIG.as_ref().map_err(VarError::clone)?;
        Ok((user, pass))
    }

    impl HourlyLimiter {
        const LIMIT: u32 = 60;
        const WINDOW: Duration = Duration::from_secs(60 * 60);

        fn new() -> Self {
            Self {
                epoch: Instant::now(),
                n: 0,
            }
        }

        fn limit(&mut self) -> Result<(), Box<dyn Error>> {
            #[derive(Debug)]
            struct RateLimitError;
            impl Display for RateLimitError {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    write!(f, "Rate limit reached!")
                }
            }
            impl Error for RateLimitError {}

            let now = Instant::now();
            if now.duration_since(self.epoch) >= Self::WINDOW {
                self.epoch = now;
                self.n = 1;
                Ok(())
            } else if self.n < Self::LIMIT {
                self.n += 1;
                Ok(())
            } else {
                Err(RateLimitError.into())
            }
        }
    }

    /// Envia `lead` a `LEADS_INBOX`, amb `lead.mail_subject()`,
    /// `lead.mail_body()` i `Reply-To: lead.email`, i una còpia a l'adreça
    /// que ha donat l'empresa.
    ///
    /// Al registre només hi va l'assumpte (el nom de l'empresa): les dades de
    /// contacte (nom, correu, telèfon, missatge) no s'han de guardar als logs.
    pub async fn send_mail(lead: &LeadRequest) -> Result<(), Box<dyn Error>> {
        RATE_LIMIT.lock().unwrap().limit()?;
        let (user, pass) = get_mail()?;

        let form = lead.to_string();
        let msg_intern = MessageBuilder::new()
            .from(("MEME de Web", user))
            .to(("Comissió d'Empreses", user))
            .reply_to((lead.name.clone(), lead.email.clone()))
            .header("Auto-Submitted", Text::new("auto-generated"))
            .subject(format!(
                "Resposta formulari web: {}",
                one_line(&lead.company)
            ))
            .html_body(html_page(&markdown::to_html(&form)))
            .text_body(&form);

        let form = format!("# Gràcies per la teva resposta!\n{form}");
        let msg_extern = MessageBuilder::new()
            .from(("MEMEnginy UAB", user))
            .to((
                format!("{} - {}", one_line(&lead.name), one_line(&lead.company)),
                lead.email.clone(),
            ))
            .header("Auto-Submitted", Text::new("auto-generated"))
            .subject("Còpia resposta formulari web MEMEnginy")
            .html_body(html_page(&markdown::to_html(&form)))
            .text_body(form);

        let mut client = SmtpClientBuilder::new("smtp.gmail.com", 465)?
            .implicit_tls(true)
            .credentials(Credentials::new(user, pass))
            .connect()
            .await?;

        client.send(msg_intern).await?;
        client.send(msg_extern).await?;

        Ok(())
    }
}

/// El text en una sola línia: els espais (salts de línia inclosos) es
/// redueixen a un.
fn one_line(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Escapa el que el markdown interpretaria dins d'una línia (èmfasi, codi,
/// enllaços, HTML, entitats), perquè el que escriu qui omple el formulari es
/// vegi com a text i no pugui inserir-hi enllaços ni imatges: la còpia surt
/// cap a l'adreça que ell mateix ha escrit. Un `_` entre lletres es deixa
/// tal qual (no pot obrir cap èmfasi), així `anna_puig@acme.cat` no queda
/// ple de barres.
fn escape_markdown(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let is_word = |at: Option<usize>| {
        at.and_then(|at| chars.get(at))
            .is_some_and(|c| c.is_alphanumeric())
    };
    let mut escaped = String::with_capacity(text.len());
    for (at, &c) in chars.iter().enumerate() {
        let special = match c {
            '\\' | '`' | '*' | '[' | ']' | '<' | '&' => true,
            '_' => !(is_word(at.checked_sub(1)) && is_word(Some(at + 1))),
            _ => false,
        };
        if special {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

/// Igual que `escape_markdown`, però per a una línia sencera d'un bloc de
/// text: també escapa el que, al principi de línia, la convertiria en un
/// títol, una llista, una cita, una tanca de codi o una línia de títol.
fn escape_markdown_line(line: &str) -> String {
    let line = escape_markdown(line.trim());
    match line.chars().next() {
        Some('#' | '-' | '+' | '=' | '>' | '~') => format!("\\{line}"),
        Some(c) if c.is_ascii_digit() => {
            // Les xifres són ASCII: l'índex en bytes és el de caràcters.
            let digits = line.chars().take_while(char::is_ascii_digit).count();
            if line[digits..].starts_with(['.', ')']) {
                format!("{}\\{}", &line[..digits], &line[digits..])
            } else {
                line
            }
        }
        _ => line,
    }
}

/// La petició en markdown: és el cos del correu (en text i, passat per
/// `markdown::to_html`, en HTML). Les dades de qui omple el formulari
/// s'escapen, així que mai s'hi interpreta cap markdown.
impl Display for LeadRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn item(f: &mut fmt::Formatter<'_>, label: &str, value: &str) -> fmt::Result {
            writeln!(f, "- **{label}:** {}", escape_markdown(&one_line(value)))
        }

        item(f, "Empresa", &self.company)?;
        item(f, "Nom i cognoms", &self.name)?;
        item(f, "Correu", &self.email)?;
        if let Some(phone) = &self.phone {
            item(f, "Telèfon", phone)?;
        }
        item(f, "Sector", &self.sector)?;
        let interests: Vec<_> = self.interests.iter().map(|i| i.label()).collect();
        item(f, "Interessos", &interests.join(", "))?;
        item(
            f,
            "Política de privacitat",
            if self.privacy {
                "acceptada"
            } else {
                "no acceptada"
            },
        )?;

        if let Some(message) = &self.message {
            writeln!(f, "\n## Missatge\n")?;
            // Cita, amb salt de línia dur (dos espais) entre línies d'un
            // mateix paràgraf perquè es respecti el que ha escrit.
            let lines: Vec<_> = message.lines().map(str::trim).collect();
            for (at, line) in lines.iter().enumerate() {
                if line.is_empty() {
                    writeln!(f, ">")?;
                    continue;
                }
                let continues = lines.get(at + 1).is_some_and(|next| !next.is_empty());
                let hard_break = if continues { "  " } else { "" };
                writeln!(f, "> {}{hard_break}", escape_markdown_line(line))?;
            }
        }
        Ok(())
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

    fn full_request() -> LeadRequest {
        let mut form = filled();
        form.phone = "+34 93 581 10 00".into();
        form.message = "Hola\nQuè tal?".into();
        form.set_interest_indices(&HashSet::from([0, 1]));
        form.validate().unwrap()
    }

    #[test]
    fn markdown_has_every_field() {
        assert_eq!(
            full_request().to_string(),
            "- **Empresa:** Acme\n\
             - **Nom i cognoms:** Anna Puig\n\
             - **Correu:** anna@acme.cat\n\
             - **Telèfon:** +34 93 581 10 00\n\
             - **Sector:** Consultoria\n\
             - **Interessos:** Estand, Entrevistes 1 a 1\n\
             - **Política de privacitat:** acceptada\n\
             \n\
             ## Missatge\n\
             \n\
             > Hola  \n\
             > Què tal?\n"
        );
    }

    #[test]
    fn markdown_skips_absent_optionals() {
        let text = filled().validate().unwrap().to_string();
        assert!(!text.contains("Telèfon"));
        assert!(!text.contains("Missatge"));
    }

    #[test]
    fn markdown_does_not_interpret_what_people_type() {
        let mut form = filled();
        form.company = "**Acme**\n# Fals".into();
        form.message = "![](http://x/p.png) [clic](http://x)\n# Títol\n1. u\n- v\n<b>x</b>".into();
        let text = form.validate().unwrap().to_string();
        assert!(text.contains(r"- **Empresa:** \*\*Acme\*\* # Fals"));
        assert!(text.contains(r"> !\[\](http://x/p.png) \[clic\](http://x)  "));
        assert!(text.contains(r"> \# Títol  "));
        assert!(text.contains(r"> 1\. u  "));
        assert!(text.contains(r"> \- v  "));
        assert!(text.contains(r"> \<b>x\</b>"));
    }

    #[test]
    fn underscores_between_letters_are_left_alone() {
        assert_eq!(escape_markdown("anna_puig@acme.cat"), "anna_puig@acme.cat");
        assert_eq!(escape_markdown("_a_"), "\\_a\\_");
    }

    #[test]
    fn email_cannot_add_recipients() {
        for bad in [
            "a>,<b@c.cat",
            "a@c.cat>",
            "\"a\"@c.cat",
            "a;b@c.cat",
            "a(b)@c.cat",
        ] {
            assert!(!looks_like_email(bad), "{bad}");
        }
    }
}
