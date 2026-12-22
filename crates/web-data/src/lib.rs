pub mod company_lead;
pub mod faqs;
pub mod flickr;
pub mod news_post;

#[cfg(feature = "server")]
pub fn install_default_crypto_provider() {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .unwrap();
}
