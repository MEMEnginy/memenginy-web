# MEMEnginy Web

Aquest repositori conté el codi de la [web de la MEMEnginy](https://memenginy.cat). Aquesta fa servir el framework de [Dioxus](https://dioxuslabs.com). El llenguatge principal és [Rust](https://rust-lang.org), amb estils escrits en [SCSS](https://sass-lang.com/).

## Tour

L'estructura del codi és la següent, i està dissenyada per poder-se reutilitzar molt codi al MEMEnginy HUB (l'app interna per participants i empreses).

- `src/`: El codi únic per a la web.
  - `main.rs`: el punt d'entrada de la web.
  - `views/`: les "vistes" de la web; és a dir, pàgines senceres.
  - `components/`: trossos de la web reutilitzables que depenen del servidor de la web.
  - `*.rs`: la resta d'arxius incorporen temes de SEO, principalment.
- `crates/`: paquets reutilitzables.
  - `web-components/`: trossos reutilitzables a la web i al HUB. Coses com botons, per exemple.
  - `web-components-styles/`: el SCSS dels components a `web-components`.
  - `web-styles-common/`: el SCSS compartit per la web i el HUB.
  - `web-styles/`: ajunta tot el SCSS de la web en un fitxer únic.
  - `web-data/`: on resideix (o hauria de residir) el contingut de la web que s'ha de traduir i pot dependre del servidor.
- `assets/`: fitxers que fa servir la web i no tenen una URL pública.
- `public/`: fitxers amb una URL pública. S'ha de fer neteja i ficar aquí les fotos dels articles.
- `content/news/`: els [articles](https://memenginy.cat/novetats) de la web. Es pot fer neteja i moure a `web-data`.
- `index.html`: la "plantilla" sobre la qual Dioxus posa el contingut HTML generat.

## Desenvolupament

Heu de tenir instal·lada la [toolchain de Rust](https://rust-lang.org/tools/install/) i les [eines de Dioxus](https://dioxuslabs.com/learn/0.7/getting_started/). Per veure la web, podeu fer servir aquesta comanda:
```sh
dx serve
```

S'haurien d'autorecarregar els canvis al codi Rust, però en aquests moments no és possible amb el SCSS.

També s'inclou una `Dockerfile` per poder provar el desplegament al servidor.
