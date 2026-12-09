// Beträge werden als `25_000_00` geschrieben: die letzten beiden Ziffern sind
// die Cent, davor die Euro mit Tausendertrennung. Clippys Vorschlag `2_500_000`
// wäre gleichmäßiger gruppiert, aber im Geldkontext deutlich schwerer zu lesen.
#![allow(clippy::inconsistent_digit_grouping)]

use crate::domain::umsatz::{
    anteil_prozent, entgelte_ab_ueberschreitung_cent, grenze_laufendes_jahr_cent, hinweise,
    statusbefund, warnstufe, Hinweis, Statusbefund, Warnstufe, GRENZE_VORJAHR_CENT,
};
use crate::error::AppResult;
use serde::Serialize;
use sqlx::SqlitePool;

/// Kennzahlen zu einer der beiden Umsatzgrenzen.
#[derive(Debug, Serialize)]
pub struct Grenze {
    pub umsatz_cent: i64,
    pub grenze_cent: i64,
    pub anteil_prozent: i64,
    pub warnstufe: Warnstufe,
}

/// Überwachung der Kleinunternehmergrenzen nach § 19 UStG.
///
/// Entsteht nur, wenn die Firma tatsächlich als Kleinunternehmer geführt wird —
/// bei Regelbesteuerung sind die Grenzen bedeutungslos und ihre Anzeige wäre
/// irreführend.
#[derive(Debug, Serialize)]
pub struct Umsatzgrenzen {
    /// Umsatz des laufenden Jahres gegen die 25.000-€-Grenze. Sie entscheidet
    /// darüber, ob die Regelung im **nächsten** Jahr noch gilt.
    pub laufendes_jahr_gegen_vorjahresgrenze: Grenze,
    /// Umsatz des laufenden Jahres gegen die 100.000-€-Grenze. Ihre
    /// Überschreitung beendet den Status sofort.
    pub laufendes_jahr_gegen_jahresgrenze: Grenze,
    /// Umsatz des Vorjahres gegen die 25.000-€-Grenze. Sie entscheidet darüber,
    /// ob die Regelung im laufenden Jahr überhaupt gilt.
    pub vorjahr_gegen_vorjahresgrenze: Grenze,
    pub befund: Statusbefund,
    /// Ob das laufende Jahr das Gründungsjahr ist — dann gilt die niedrigere Grenze.
    pub ist_gruendungsjahr: bool,
    /// Was die Lage konkret bedeutet und was zu tun ist. Absteigend nach Dringlichkeit.
    pub hinweise: Vec<Hinweis>,
}

#[derive(Debug, Serialize)]
pub struct OffeneRechnung {
    pub id: String,
    pub nummer: String,
    pub kunde_name: String,
    pub datum: String,
    pub faellig_am: String,
    /// Negative Werte bedeuten überfällig, positive verbleibende Tage.
    pub tage_bis_faellig: i64,
    pub offener_betrag_cent: i64,
}

#[derive(Debug, Serialize)]
pub struct OffenesAngebot {
    pub id: String,
    pub nummer: String,
    pub kunde_name: String,
    pub datum: String,
    pub summe_cent: i64,
    /// `None`, solange keine Gültigkeit hinterlegt ist — bei Angeboten von vor
    /// P16 etwa. Ein abgelaufenes Angebot erscheint gar nicht erst in dieser
    /// Liste, siehe `laden()`.
    pub gueltig_bis: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LetzterBeleg {
    pub id: String,
    pub typ: String,
    pub nummer: String,
    pub kunde_name: String,
    pub status: String,
    pub summe_cent: i64,
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub jahr: i32,
    pub umsatz_laufendes_jahr_cent: i64,
    pub umsatz_vorjahr_cent: i64,
    /// `None`, wenn die Firma nicht als Kleinunternehmer geführt wird.
    pub umsatzgrenzen: Option<Umsatzgrenzen>,
    pub offene_rechnungen: Vec<OffeneRechnung>,
    pub offene_angebote: Vec<OffenesAngebot>,
    pub letzte_belege: Vec<LetzterBeleg>,
}

/// Die in einem Kalenderjahr vereinnahmten Zahlungen, einzeln und in zeitlicher
/// Reihenfolge, **ohne Umsatzsteuer**.
///
/// § 19 Abs. 2 UStG bemisst den Gesamtumsatz nach vereinnahmten Entgelten:
/// Maßgeblich ist das Zahlungsdatum, nicht das Rechnungsdatum. Erstattungen
/// sind negative Zahlungen und mindern die Summe dadurch von selbst. Das
/// Entgelt ist der Betrag ohne Steuer (Abschn. 19.2 Abs. 2 UStAE): Gehört die
/// Zahlung zu einem Beleg, der Umsatzsteuer ausweist, zählt nur ihr
/// Nettoanteil. Bei Kleinunternehmer-Belegen — dem Normalfall — ist netto =
/// brutto und der Betrag bleibt unverändert.
///
/// Zahlungen zu soft-gelöschten Belegen bleiben außen vor — ein gelöschter
/// Beleg soll den Umsatz nicht mehr beeinflussen.
async fn netto_zahlungen_im_jahr(pool: &SqlitePool, jahr: i32) -> AppResult<Vec<i64>> {
    let von = format!("{jahr}-01-01");
    let bis = format!("{jahr}-12-31");
    let zeilen: Vec<(i64, String, String, String, i64)> = sqlx::query_as(
        "SELECT z.betrag_cent, b.id, b.status, b.kunde_snapshot, b.summe_cent FROM zahlung z \
         JOIN beleg b ON b.id = z.rechnung_id \
         WHERE z.deleted_at IS NULL AND b.deleted_at IS NULL \
           AND z.datum >= ? AND z.datum <= ? \
         ORDER BY z.datum, z.created_at, z.id",
    )
    .bind(&von)
    .bind(&bis)
    .fetch_all(pool)
    .await?;

    // Pro Beleg nur einmal nachschlagen, ob und wie viel Steuer er enthält.
    let aktuell_kleinunternehmer = crate::commands::firma::get(pool).await?.kleinunternehmer;
    let mut netto_je_beleg: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut ergebnis = Vec::with_capacity(zeilen.len());
    for (betrag_cent, beleg_id, status, snapshot, summe_cent) in zeilen {
        let kleinunternehmer = if status == "entwurf" {
            aktuell_kleinunternehmer
        } else {
            crate::commands::belege::snapshot_kleinunternehmer(&snapshot)
        };
        if kleinunternehmer {
            ergebnis.push(betrag_cent);
            continue;
        }
        let netto_summe = match netto_je_beleg.get(&beleg_id) {
            Some(netto) => *netto,
            None => {
                let positionen: Vec<(i64, i64)> = sqlx::query_as(
                    "SELECT ust_satz_prozent, positionssumme_cent FROM belegposition \
                     WHERE beleg_id = ? AND deleted_at IS NULL",
                )
                .bind(&beleg_id)
                .fetch_all(pool)
                .await?;
                let netto: i64 = crate::domain::steuer::aufschluesselung(&positionen)
                    .iter()
                    .map(|z| z.netto_cent)
                    .sum();
                netto_je_beleg.insert(beleg_id.clone(), netto);
                netto
            }
        };
        ergebnis.push(crate::domain::steuer::netto_anteil_cent(betrag_cent, netto_summe, summe_cent));
    }
    Ok(ergebnis)
}

fn grenze_bilden(umsatz_cent: i64, grenze_cent: i64) -> Grenze {
    Grenze {
        umsatz_cent,
        grenze_cent,
        anteil_prozent: anteil_prozent(umsatz_cent, grenze_cent),
        warnstufe: warnstufe(umsatz_cent, grenze_cent),
    }
}

/// Tage von `heute` bis `ziel`; negativ, wenn `ziel` in der Vergangenheit liegt.
fn tage_bis(heute: chrono::NaiveDate, ziel: chrono::NaiveDate) -> i64 {
    (ziel - heute).num_days()
}

pub async fn laden(pool: &SqlitePool, heute: chrono::NaiveDate) -> AppResult<Dashboard> {
    let jahr = heute.format("%Y").to_string().parse::<i32>().unwrap_or(1970);
    let zahlungen_laufend = netto_zahlungen_im_jahr(pool, jahr).await?;
    let umsatz_laufendes_jahr_cent: i64 = zahlungen_laufend.iter().sum();
    let umsatz_vorjahr_cent: i64 = netto_zahlungen_im_jahr(pool, jahr - 1).await?.iter().sum();

    let firma = crate::commands::firma::get(pool).await?;
    // Ohne Angabe wird der Regelfall angenommen: ein Vorjahr existiert.
    let ist_gruendungsjahr = firma.gruendungsjahr == Some(jahr as i64);
    let umsatzgrenzen = if firma.kleinunternehmer {
        Some(Umsatzgrenzen {
            laufendes_jahr_gegen_vorjahresgrenze: grenze_bilden(
                umsatz_laufendes_jahr_cent,
                GRENZE_VORJAHR_CENT,
            ),
            laufendes_jahr_gegen_jahresgrenze: grenze_bilden(
                umsatz_laufendes_jahr_cent,
                grenze_laufendes_jahr_cent(ist_gruendungsjahr),
            ),
            vorjahr_gegen_vorjahresgrenze: grenze_bilden(umsatz_vorjahr_cent, GRENZE_VORJAHR_CENT),
            befund: statusbefund(umsatz_vorjahr_cent, umsatz_laufendes_jahr_cent, ist_gruendungsjahr),
            ist_gruendungsjahr,
            hinweise: hinweise(
                umsatz_vorjahr_cent,
                umsatz_laufendes_jahr_cent,
                ist_gruendungsjahr,
                entgelte_ab_ueberschreitung_cent(
                    &zahlungen_laufend,
                    grenze_laufendes_jahr_cent(ist_gruendungsjahr),
                ),
            ),
        })
    } else {
        None
    };

    // Offene Rechnungen: gestellt, noch nicht vollständig bezahlt. Stornobelege
    // bleiben außen vor — sie sind Gegenbuchungen, keine Forderungen.
    let offene_posten = crate::commands::belege::offene_posten(pool).await?;
    let mut offene_rechnungen: Vec<OffeneRechnung> = offene_posten
        .into_iter()
        .filter(|p| p.beleg.storno_von_id.is_none() && p.offener_betrag_cent > 0)
        .map(|p| {
            let faellig = chrono::NaiveDate::parse_from_str(&p.beleg.datum, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.checked_add_signed(chrono::Duration::days(p.beleg.zahlungsziel_tage)));
            OffeneRechnung {
                id: p.beleg.id,
                nummer: p.beleg.nummer.unwrap_or_default(),
                kunde_name: p.beleg.kunde_snapshot_name.unwrap_or_default(),
                datum: p.beleg.datum,
                faellig_am: faellig.map(|d| d.to_string()).unwrap_or_default(),
                tage_bis_faellig: faellig.map(|d| tage_bis(heute, d)).unwrap_or(0),
                offener_betrag_cent: p.offener_betrag_cent,
            }
        })
        .collect();
    // Am dringendsten zuerst: die am längsten überfällige Rechnung oben.
    offene_rechnungen.sort_by_key(|r| r.tage_bis_faellig);

    let heute_iso = heute.format("%Y-%m-%d").to_string();
    let angebote: Vec<crate::commands::belege::Beleg> =
        crate::commands::belege::list(pool, Some("angebot".into()), None, None).await?;
    let offene_angebote = angebote
        .into_iter()
        .filter(|b| ["festgeschrieben", "angenommen"].contains(&b.status.as_str()))
        // Ein abgelaufenes Angebot ist keine offene Position mehr — unabhängig
        // vom Status, den dafür niemand von Hand umstellt. Ohne diesen Filter
        // zeigte die Übersicht auf Dauer auch Angebote von vor einem halben
        // Jahr, und die Zahl wurde bedeutungslos. Kein Datum (Angebote von vor
        // dieser Funktion) heißt: unbefristet, bleibt also offen.
        .filter(|b| b.gueltig_bis.as_deref().is_none_or(|g| g >= heute_iso.as_str()))
        .map(|b| OffenesAngebot {
            id: b.id,
            nummer: b.nummer.unwrap_or_default(),
            kunde_name: b.kunde_snapshot_name.unwrap_or_default(),
            datum: b.datum,
            summe_cent: b.summe_cent,
            gueltig_bis: b.gueltig_bis,
        })
        .collect();

    let letzte: Vec<crate::commands::belege::Beleg> = sqlx::query_as(&format!(
        "SELECT {} FROM beleg WHERE deleted_at IS NULL ORDER BY updated_at DESC LIMIT 5",
        crate::commands::belege::BELEG_SPALTEN
    ))
    .fetch_all(pool)
    .await?;
    let letzte_belege = letzte
        .into_iter()
        .map(crate::commands::belege::mit_snapshot_name)
        .map(|b| LetzterBeleg {
            id: b.id,
            typ: b.typ,
            nummer: b.nummer.unwrap_or_default(),
            kunde_name: b.kunde_snapshot_name.unwrap_or_default(),
            status: b.status,
            summe_cent: b.summe_cent,
        })
        .collect();

    Ok(Dashboard {
        jahr,
        umsatz_laufendes_jahr_cent,
        umsatz_vorjahr_cent,
        umsatzgrenzen,
        offene_rechnungen,
        offene_angebote,
        letzte_belege,
    })
}

#[tauri::command]
pub async fn dashboard_laden(pool: tauri::State<'_, SqlitePool>) -> AppResult<Dashboard> {
    laden(&pool, chrono::Local::now().date_naive()).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::belege::{
        create as beleg_create, erfasse_zahlung, position_speichern, stellen, BelegNeu,
        BelegpositionNeu, ZahlungNeu,
    };

    async fn test_pool() -> (tempfile::TempDir, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let p = crate::db::init_db(&dir.path().join("t.db")).await.unwrap();
        (dir, p)
    }

    fn tag(iso: &str) -> chrono::NaiveDate {
        chrono::NaiveDate::parse_from_str(iso, "%Y-%m-%d").unwrap()
    }

    /// Legt eine gestellte Rechnung über `betrag_cent` an und gibt ihre Id zurück.
    async fn rechnung_stellen(pool: &SqlitePool, betrag_cent: i64, datum: &str) -> String {
        let kunde_id = crate::commands::kunden::create(pool, crate::commands::kunden::KundeNeu {
            typ: "firma".into(), name: "ACME GmbH".into(), zahlungsziel_tage: 14,
            notizen: "".into(), ust_idnr: "".into(), email: "".into(),
            leitweg_id: "".into(), kaeuferreferenz: "".into(),
        }).await.unwrap().id;
        crate::commands::kunden::adresse_speichern(pool, crate::commands::kunden::Adresse {
            id: "".into(), kunde_id: kunde_id.clone(), typ: "rechnung".into(),
            strasse: "Weg 5".into(), plz: "10117".into(), ort: "Berlin".into(),
            land: "DE".into(), ist_standard: true,
        }).await.unwrap();
        let artikel_id = crate::commands::artikel::create(pool, crate::commands::artikel::ArtikelNeu {
            bezeichnung: "Leistung".into(), beschreibung: "".into(),
            einheit_id: "e0000000-0000-0000-0000-000000000001".into(),
            standardpreis_cent: betrag_cent, ust_satz_prozent: 19,
        }).await.unwrap().id;
        let beleg = beleg_create(pool, BelegNeu {
            typ: "rechnung".into(), kunde_id, datum: datum.into(),
            leistungsdatum: datum.into(), leistungsdatum_bis: None, zahlungsziel_tage: 14,
            kopftext: "".into(), fusstext: "".into(), gutschrift_zu_id: None,
        }).await.unwrap();
        position_speichern(pool, BelegpositionNeu {
            id: "".into(), beleg_id: beleg.id.clone(), artikel_id: Some(artikel_id),
            bezeichnung: "".into(), einheit_kuerzel: "".into(), einzelpreis_cent: None, menge: 1000, ust_satz_prozent: None,
        }).await.unwrap();
        stellen(pool, beleg.id).await.unwrap().id
    }

    async fn zahlen(pool: &SqlitePool, rechnung_id: &str, betrag_cent: i64, datum: &str) {
        erfasse_zahlung(pool, ZahlungNeu {
            rechnung_id: rechnung_id.into(), datum: datum.into(),
            betrag_cent, notiz: "".into(),
        }).await.unwrap();
    }

    /// § 19 Abs. 2 UStG bemisst den Gesamtumsatz nach vereinnahmten Entgelten.
    /// Maßgeblich ist also das Zahlungsdatum, nicht das Rechnungsdatum — eine im
    /// Dezember gestellte, im Januar bezahlte Rechnung zählt ins neue Jahr.
    #[tokio::test]
    async fn umsatz_zaehlt_nach_zahlungsdatum_nicht_nach_rechnungsdatum() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 10_000_00, "2025-12-20").await;
        zahlen(&pool, &rechnung, 10_000_00, "2026-01-15").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_vorjahr_cent, 0, "2025 floss kein Geld");
        assert_eq!(d.umsatz_laufendes_jahr_cent, 10_000_00);
    }

    /// Erstattungen sind negative Zahlungen und mindern den vereinnahmten Umsatz.
    #[tokio::test]
    async fn erstattung_mindert_den_umsatz() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 5_000_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 5_000_00, "2026-02-05").await;
        zahlen(&pool, &rechnung, -2_000_00, "2026-03-01").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_laufendes_jahr_cent, 3_000_00);
    }

    /// Die Umsatzgrenzen bemessen sich nach dem Entgelt ohne Umsatzsteuer. Eine
    /// Zahlung auf einen Beleg, der Steuer ausweist (etwa aus einem Jahr in
    /// Regelbesteuerung), zählt deshalb nur mit ihrem Nettoanteil.
    #[tokio::test]
    async fn zahlung_auf_beleg_mit_umsatzsteuer_zaehlt_netto() {
        let (_dir, pool) = test_pool().await;
        sqlx::query("UPDATE firma SET kleinunternehmer = 0").execute(&pool).await.unwrap();
        let rechnung = rechnung_stellen(&pool, 1_190_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 1_190_00, "2026-02-05").await;
        sqlx::query("UPDATE firma SET kleinunternehmer = 1").execute(&pool).await.unwrap();

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_laufendes_jahr_cent, 1_000_00, "1.190 € brutto = 1.000 € netto");
    }

    /// Eine Teilzahlung enthält anteilig Steuer.
    #[tokio::test]
    async fn teilzahlung_auf_beleg_mit_umsatzsteuer_zaehlt_anteilig_netto() {
        let (_dir, pool) = test_pool().await;
        sqlx::query("UPDATE firma SET kleinunternehmer = 0").execute(&pool).await.unwrap();
        let rechnung = rechnung_stellen(&pool, 1_190_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 595_00, "2026-02-05").await;
        sqlx::query("UPDATE firma SET kleinunternehmer = 1").execute(&pool).await.unwrap();

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_laufendes_jahr_cent, 500_00);
    }

    /// Kleinunternehmer-Belege weisen keine Steuer aus: Der Betrag zählt voll.
    #[tokio::test]
    async fn zahlung_auf_kleinunternehmer_beleg_zaehlt_voll() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 1_190_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 1_190_00, "2026-02-05").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_laufendes_jahr_cent, 1_190_00);
    }

    /// BMF-Beispiel (Abschn. 19.1 Abs. 2 UStAE): 80.000 € bisher, ein Kunde zahlt
    /// 40.000 €. Der ganze Eingang ist steuerpflichtig — nicht nur die 20.000 €
    /// oberhalb der Grenze.
    #[tokio::test]
    async fn grenzueberschreitender_eingang_ist_in_voller_hoehe_steuerpflichtig() {
        let (_dir, pool) = test_pool().await;
        let erste = rechnung_stellen(&pool, 80_000_00, "2026-02-01").await;
        zahlen(&pool, &erste, 80_000_00, "2026-02-10").await;
        let zweite = rechnung_stellen(&pool, 40_000_00, "2026-03-01").await;
        zahlen(&pool, &zweite, 40_000_00, "2026-03-10").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        let grenzen = d.umsatzgrenzen.expect("Kleinunternehmer hat Grenzen");
        assert_eq!(grenzen.befund, Statusbefund::EntfallenWegenLaufendemJahr);
        let folge = grenzen.hinweise[0].finanzielle_folge.as_ref().expect("Betrag fehlt");
        assert_eq!(folge.grundlage_cent, 40_000_00, "der ganze Eingang, nicht nur 20.000 €");
    }

    /// Legt eine festgeschriebene kaufmännische Gutschrift über `betrag_cent`
    /// (positiv erfasst, intern negiert) an und gibt ihre Id zurück.
    async fn gutschrift_festschreiben(pool: &SqlitePool, betrag_cent: i64, datum: &str) -> String {
        let kunde_id = crate::commands::kunden::create(pool, crate::commands::kunden::KundeNeu {
            typ: "firma".into(), name: "ACME GmbH".into(), zahlungsziel_tage: 14,
            notizen: "".into(), ust_idnr: "".into(), email: "".into(),
            leitweg_id: "".into(), kaeuferreferenz: "".into(),
        }).await.unwrap().id;
        crate::commands::kunden::adresse_speichern(pool, crate::commands::kunden::Adresse {
            id: "".into(), kunde_id: kunde_id.clone(), typ: "rechnung".into(),
            strasse: "Weg 5".into(), plz: "10117".into(), ort: "Berlin".into(),
            land: "DE".into(), ist_standard: true,
        }).await.unwrap();
        let artikel_id = crate::commands::artikel::create(pool, crate::commands::artikel::ArtikelNeu {
            bezeichnung: "Leistung".into(), beschreibung: "".into(),
            einheit_id: "e0000000-0000-0000-0000-000000000001".into(),
            standardpreis_cent: betrag_cent, ust_satz_prozent: 19,
        }).await.unwrap().id;
        let beleg = beleg_create(pool, BelegNeu {
            typ: "gutschrift".into(), kunde_id, datum: datum.into(),
            leistungsdatum: datum.into(), leistungsdatum_bis: None, zahlungsziel_tage: 0,
            kopftext: "".into(), fusstext: "".into(), gutschrift_zu_id: None,
        }).await.unwrap();
        position_speichern(pool, BelegpositionNeu {
            id: "".into(), beleg_id: beleg.id.clone(), artikel_id: Some(artikel_id),
            bezeichnung: "".into(), einheit_kuerzel: "".into(), einzelpreis_cent: None, menge: 1000, ust_satz_prozent: None,
        }).await.unwrap();
        stellen(pool, beleg.id).await.unwrap().id
    }

    /// Eine Erstattung auf eine Gutschrift ist eine negative Zahlung und senkt
    /// den laufenden vereinnahmten Umsatz.
    #[tokio::test]
    async fn erstattung_auf_gutschrift_senkt_den_laufenden_umsatz() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 5_000_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 5_000_00, "2026-02-05").await;

        let g = gutschrift_festschreiben(&pool, 2_000_00, "2026-03-01").await;
        zahlen(&pool, &g, -2_000_00, "2026-03-10").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.umsatz_laufendes_jahr_cent, 3_000_00);
    }

    /// Eine festgeschriebene Gutschrift ist eine Gegenbuchung mit negativer
    /// Summe, keine Forderung — sie darf nicht als offener Posten erscheinen.
    #[tokio::test]
    async fn gutschrift_ist_kein_offener_posten() {
        let (_dir, pool) = test_pool().await;
        gutschrift_festschreiben(&pool, 2_000_00, "2026-03-01").await;

        let posten = crate::commands::belege::offene_posten(&pool).await.unwrap();
        assert!(posten.iter().all(|p| p.beleg.typ == "rechnung"));

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert!(d.offene_rechnungen.is_empty());
    }

    /// Bei Regelbesteuerung sind die Kleinunternehmergrenzen bedeutungslos —
    /// sie anzuzeigen wäre irreführend.
    #[tokio::test]
    async fn ohne_kleinunternehmerstatus_gibt_es_keine_grenzen() {
        let (_dir, pool) = test_pool().await;
        let mut firma = crate::commands::firma::get(&pool).await.unwrap();
        firma.name = "Meine Firma".into();
        firma.strasse = "Weg 1".into();
        firma.plz = "10115".into();
        firma.ort = "Berlin".into();
        firma.steuernummer = "12/345/67890".into();
        firma.kleinunternehmer = false;
        crate::commands::firma::save(&pool, firma).await.unwrap();

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert!(d.umsatzgrenzen.is_none());
        // Der Jahresumsatz bleibt trotzdem sichtbar — er ist unabhängig davon nützlich.
        assert_eq!(d.umsatz_laufendes_jahr_cent, 0);
    }

    #[tokio::test]
    async fn mit_kleinunternehmerstatus_werden_beide_grenzen_ausgewiesen() {
        let (_dir, pool) = test_pool().await;
        let mut firma = crate::commands::firma::get(&pool).await.unwrap();
        firma.name = "Meine Firma".into();
        firma.strasse = "Weg 1".into();
        firma.plz = "10115".into();
        firma.ort = "Berlin".into();
        firma.steuernummer = "12/345/67890".into();
        firma.kleinunternehmer = true;
        crate::commands::firma::save(&pool, firma).await.unwrap();
        let rechnung = rechnung_stellen(&pool, 21_000_00, "2026-02-01").await;
        zahlen(&pool, &rechnung, 21_000_00, "2026-02-05").await;

        let g = laden(&pool, tag("2026-06-01")).await.unwrap().umsatzgrenzen.unwrap();
        assert_eq!(g.laufendes_jahr_gegen_vorjahresgrenze.anteil_prozent, 84);
        assert_eq!(g.laufendes_jahr_gegen_vorjahresgrenze.warnstufe, Warnstufe::Annaeherung);
        assert_eq!(g.laufendes_jahr_gegen_jahresgrenze.warnstufe, Warnstufe::Keine);
        assert_eq!(g.befund, Statusbefund::Gegeben);
    }

    #[tokio::test]
    async fn offene_rechnung_weist_faelligkeit_und_ueberfaelligkeit_aus() {
        let (_dir, pool) = test_pool().await;
        rechnung_stellen(&pool, 1_000_00, "2026-05-01").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.offene_rechnungen.len(), 1);
        let r = &d.offene_rechnungen[0];
        assert_eq!(r.faellig_am, "2026-05-15", "Belegdatum plus 14 Tage Zahlungsziel");
        assert_eq!(r.tage_bis_faellig, -17, "seit 17 Tagen überfällig");
        assert_eq!(r.offener_betrag_cent, 1_000_00);
    }

    #[tokio::test]
    async fn bezahlte_rechnung_ist_kein_offener_posten_mehr() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 1_000_00, "2026-05-01").await;
        zahlen(&pool, &rechnung, 1_000_00, "2026-05-10").await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert!(d.offene_rechnungen.is_empty());
    }

    /// Ein Stornobeleg ist eine Gegenbuchung, keine Forderung — er darf nicht als
    /// offener Posten erscheinen.
    #[tokio::test]
    async fn stornobeleg_ist_kein_offener_posten() {
        let (_dir, pool) = test_pool().await;
        let rechnung = rechnung_stellen(&pool, 1_000_00, "2026-05-01").await;
        crate::commands::belege::storniere_rechnung(&pool, rechnung).await.unwrap();

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert!(
            d.offene_rechnungen.is_empty(),
            "weder die stornierte Rechnung noch der Gegenbeleg sind Forderungen, war: {:?}",
            d.offene_rechnungen
        );
    }

    #[tokio::test]
    async fn offene_rechnungen_stehen_nach_dringlichkeit() {
        let (_dir, pool) = test_pool().await;
        rechnung_stellen(&pool, 100_00, "2026-05-20").await; // fällig 03.06.
        rechnung_stellen(&pool, 200_00, "2026-04-01").await; // fällig 15.04., am längsten überfällig

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.offene_rechnungen[0].faellig_am, "2026-04-15");
        assert_eq!(d.offene_rechnungen[1].faellig_am, "2026-06-03");
    }

    /// Legt ein festgeschriebenes Angebot mit der angegebenen Gültigkeit an.
    /// `gueltig_bis: None` heißt: die Vorgabe der Einstellung greift (30 Tage).
    async fn angebot_stellen(pool: &SqlitePool, datum: &str, gueltig_bis: Option<&str>) -> String {
        let kunde_id = crate::commands::kunden::create(pool, crate::commands::kunden::KundeNeu {
            typ: "firma".into(), name: "ACME GmbH".into(), zahlungsziel_tage: 14,
            notizen: "".into(), ust_idnr: "".into(), email: "".into(),
            leitweg_id: "".into(), kaeuferreferenz: "".into(),
        }).await.unwrap().id;
        let artikel_id = crate::commands::artikel::create(pool, crate::commands::artikel::ArtikelNeu {
            bezeichnung: "Leistung".into(), beschreibung: "".into(),
            einheit_id: "e0000000-0000-0000-0000-000000000001".into(),
            standardpreis_cent: 1_000_00, ust_satz_prozent: 19,
        }).await.unwrap().id;
        let beleg = beleg_create(pool, BelegNeu {
            typ: "angebot".into(), kunde_id, datum: datum.into(),
            leistungsdatum: datum.into(), leistungsdatum_bis: None, zahlungsziel_tage: 14,
            kopftext: "".into(), fusstext: "".into(), gutschrift_zu_id: None,
        }).await.unwrap();
        position_speichern(pool, BelegpositionNeu {
            id: "".into(), beleg_id: beleg.id.clone(), artikel_id: Some(artikel_id),
            bezeichnung: "".into(), einheit_kuerzel: "".into(), einzelpreis_cent: None, menge: 1000, ust_satz_prozent: None,
        }).await.unwrap();
        let gestellt = stellen(pool, beleg.id).await.unwrap();
        if let Some(bis) = gueltig_bis {
            sqlx::query("UPDATE beleg SET gueltig_bis = ? WHERE id = ?")
                .bind(bis).bind(&gestellt.id).execute(pool).await.unwrap();
        }
        gestellt.id
    }

    /// Der eigentliche Befund hinter P16: Ein abgelaufenes Angebot ist keine
    /// offene Position mehr — unabhängig davon, ob jemand von Hand den Status
    /// „Abgelaufen" gesetzt hat. Das tut in der Praxis niemand.
    #[tokio::test]
    async fn abgelaufene_angebote_stehen_nicht_mehr_unter_offenen_angeboten() {
        let (_dir, pool) = test_pool().await;
        angebot_stellen(&pool, "2026-01-01", Some("2026-01-31")).await; // längst abgelaufen
        angebot_stellen(&pool, "2026-05-01", Some("2026-12-31")).await; // noch gültig

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.offene_angebote.len(), 1, "war: {:?}", d.offene_angebote);
        assert_eq!(d.offene_angebote[0].gueltig_bis.as_deref(), Some("2026-12-31"));
    }

    /// Gültig „bis" ist inklusiv: Am letzten Tag zählt das Angebot noch als offen.
    #[tokio::test]
    async fn ein_angebot_gilt_am_tag_seines_ablaufs_noch_als_offen() {
        let (_dir, pool) = test_pool().await;
        angebot_stellen(&pool, "2026-05-01", Some("2026-06-01")).await;

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.offene_angebote.len(), 1);
    }

    /// Angebote von vor dieser Funktion haben kein Gültigkeitsdatum — sie
    /// bleiben unbefristet offen, statt plötzlich zu verschwinden.
    #[tokio::test]
    async fn ein_angebot_ohne_gueltigkeitsdatum_bleibt_offen() {
        let (_dir, pool) = test_pool().await;
        let id = angebot_stellen(&pool, "2020-01-01", None).await;
        sqlx::query("UPDATE beleg SET gueltig_bis = NULL WHERE id = ?")
            .bind(&id).execute(&pool).await.unwrap();

        let d = laden(&pool, tag("2026-06-01")).await.unwrap();
        assert_eq!(d.offene_angebote.len(), 1);
    }
}
