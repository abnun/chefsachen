# Änderungen

Was in dieser Datei unter der jeweiligen Version steht, bekommt der Nutzer im
Aktualisierungsdialog zu sehen — `release.yml` liest den Abschnitt beim Bauen
aus und legt ihn in die `latest.json`. Nachträgliches Bearbeiten des Releases
auf GitHub ändert daran nichts mehr.

Deshalb hier in der Sprache der Anwender, nicht in der der Commits.

## 2.0.1

**Belege**

- In schmalen Fenstern bricht die Knopfreihe über einer gestellten Rechnung nicht
  mehr in eine hohe Spalte neben dem Titel um. Sie steht als eigene Zeile unter dem
  Titel, die Leiste ist bei 900 Pixel Breite rund ein Viertel niedriger.

**Umsatzgrenzen (§ 19 UStG)**

- Die Übersicht rechnet jetzt auf den Umsatz ohne Umsatzsteuer, wie es das Gesetz
  verlangt. Das betrifft Zahlungen auf Rechnungen, die Umsatzsteuer ausweisen, etwa
  aus einem Jahr mit Regelbesteuerung. Bei Rechnungen ohne Steuer ändert sich nichts.
- Überschreitest du die 100.000-€-Grenze, ist nach dem Anwendungserlass schon der
  Zahlungseingang steuerpflichtig, der die Grenze reißt, und zwar in voller Höhe, nicht
  nur der Teil darüber. Der Hinweis und die geschätzte Rücklage rechnen jetzt so.

**Mac**

- Die Produktseite im Mac App Store nennt jetzt Deutsch als Sprache statt Englisch. Menüs
  und Dialoge des Systems (Kopieren, Einsetzen, Öffnen, Sichern) erscheinen auf Deutsch.

**Unterstützen**

- Neben PayPal gibt es jetzt auch Buy Me a Coffee, in der Erinnerung und unter
  Einstellungen, Programm. Beides erscheint nur in der Fassung von GitHub.

## 2.0.0

**Neues Erscheinungsbild**
- Chefsachen sieht jetzt aus wie eine Mac-App: Seitenleiste mit Gruppen
  (Belege, Eingang, Stammdaten), Titel und Knöpfe in einer Leiste oben,
  Listen über die volle Fensterbreite, Formulare in ruhigen Gruppen wie in
  den Systemeinstellungen. Neue Akzentfarbe Petrol und ein neues App-Symbol.
- Hell- und Dunkelmodus folgen der Systemeinstellung, beide sind
  vollständig gestaltet.
- Im Normalfall bleibt die Liste leise, nur was Aufmerksamkeit braucht, ist
  farbig: offen, überfällig, storniert, Entwurf.
- Auf einer Rechnung stehen die Exporte (PDF, XRechnung, ZUGFeRD) jetzt
  zusammen, „Stornieren" ist abgesetzt. „Rechnung stellen" und
  „Festschreiben" sind nicht mehr rot, das ist der normale Weg und keine
  Warnung.
- Rückfragen und die Erklärung zur XRechnung erscheinen als Blatt über dem
  Formular, aus dem du kommst.

**Adressen schneller eingeben**
- Nach der Postleitzahl trägt Chefsachen den Ort ein oder bietet die
  passenden Orte zur Auswahl an, im Ortsfeld umgekehrt Orte mit ihrer
  Postleitzahl. Das läuft vollständig auf deinem Rechner, aus einer
  mitgelieferten Liste.
- Auf Wunsch schlägt Chefsachen beim Tippen auch Straßen vor. Dafür geht
  das Getippte an den Dienst Photon von komoot. Das ist ausgeschaltet, bis
  du es in der Ersteinrichtung oder unter Einstellungen › Adressvorschläge
  einschaltest, und lässt sich jederzeit wieder abschalten.

**Firmendaten**
- Zur deutschen IBAN trägt Chefsachen den BIC selbst ein, sofern das Feld
  leer ist. Die IBAN wird beim Tippen in Viererblöcken gegliedert, und
  eine falsche Prüfziffer fällt sofort auf.
- Der Ansprechpartner ist mit dem Firmennamen vorbelegt, das Gründungsjahr
  in der Ersteinrichtung mit dem laufenden Jahr. Beides lässt sich
  überschreiben.
- Das Feld heißt jetzt „Firmenname" statt „Name".

**Einstellungen**
- Die Einstellungen sind in Gruppen geordnet (Unternehmen, Belege, Daten und
  Datenschutz, Programm), mit einer Sprungleiste oben. Das Suchfeld findet
  Abschnitte auch über Stichwörter, etwa „IBAN", „Zahlungsziel" oder „Backup".
- Neu: Unter „Rechnungen" lässt sich ein Standard-Zahlungsziel wählen (sofort,
  7, 14 oder 30 Tage, oder eine eigene Zahl). Es gilt für neu angelegte Kunden;
  jeder Kunde und jeder Beleg kann davon abweichen.

**Rechnungs-PDF**
- Die kleine Absenderzeile über der Empfängeranschrift bricht nicht mehr um.
  Ist sie zu lang für das Anschriftfenster, wird die Schrift etwas kleiner.

**Kundenpreise**
- Ein Sonderpreis kann befristet werden: „Gültig bis" nennt den letzten Tag,
  an dem er noch gilt, etwa für einen Rabatt nur im Juli. Danach gilt wieder
  der unbefristete Sonderpreis oder der Standardpreis. Leer heißt wie bisher
  unbefristet.
- Vorhandene Kundenpreise lassen sich jetzt bearbeiten (Preis und Zeitraum),
  bisher ging nur Hinzufügen und Entfernen.
- Beim Kunden zeigt der Reiter „Sonderpreise" die Befristung ebenfalls.
- Im Reiter „Sonderpreise" und in der Meldung nach dem Anlegen eines Kunden
  führt ein Link zur Artikel-Seite, wo Sonderpreise gepflegt werden.

**Belege**
- Die Stammdaten eines Entwurfs speichern sich selbst, kurz nach der letzten
  Eingabe. Eine Leiste darunter zeigt, was gerade geschieht („Änderungen
  werden gleich gespeichert", „Alle Änderungen gespeichert"); der
  Auch das Hinzufügen, Ändern, Verschieben und Löschen von Positionen läuft
  über diese Leiste. Der Speichern-Knopf bleibt für alle, die es sofort wollen.
- Die Preise der Artikelpositionen folgen jetzt Datum, Kunde und Preisliste.
  Datiert man ein Angebot in die Zukunft, ab der ein Kundenpreis gilt, oder
  läuft ein befristeter Preis ab, passt sich der Preis an. Das geschieht beim
  Öffnen, nach dem Speichern und vor dem Festschreiben. Hat sich dabei ein
  Preis geändert, steht eine Meldung über den Positionen („Beratung 100,00 €
  → 80,00 €"), und das Festschreiben wartet, bis du die neue Summe gesehen
  hast. Ein von Hand gesetzter Preis bleibt, wie er ist.
- Ändert man in einem Entwurf das Datum, zieht das Leistungsdatum mit, solange
  es nicht bewusst davon abweicht. Bei einem Angebot rechnet sich „Gültig
  bis" aus dem Datum und der eingestellten Frist neu. Ein von Hand gesetztes
  Datum oder ein Leistungszeitraum bleibt unverändert.

**Kunden**
- Nach dem Anlegen bleibst du im Kunden. Eine Meldung erinnert an fehlende
  Adressen und Ansprechpartner, solange sie fehlen.
- Die Rolle eines Ansprechpartners lässt sich aus Vorschlägen wählen oder
  frei eintragen.

**Kleinigkeiten**
- War die IBAN mit Leerzeichen gespeichert, standen diese auch in der
  XRechnung und im ZUGFeRD-Anhang, was bei der Prüfung durch den Empfänger
  scheitern konnte. IBAN und BIC werden dort jetzt ohne Leerzeichen
  geschrieben, ebenso im Girocode.
- Daten bei Zahlungen, Kundenbelegen und Eingangsrechnungen stehen in
  deutscher Schreibweise (06.11.2026 statt 2026-11-06).
- Im Reiter „Belege" eines Kunden heißen Gutschriften jetzt Gutschrift.
- Wer Chefsachen schon nutzt, kann in der Ersteinrichtung direkt eine
  Sicherung einspielen, statt zuerst alles neu einzurichten.

## 1.4.2

**Weitere Sicherheitsaktualisierung**
- Die verschlüsselte Verbindung der Update-Prüfung und mehrere Bausteine zum
  Lesen von Rechnungs-PDFs, E-Rechnungs-XML und Sicherungsdateien sind auf den
  neuesten Stand gebracht. Damit sind bekannt gewordene Schwachstellen
  geschlossen, unter anderem eine, bei der eine manipulierte PDF-Datei die
  App beim Import zum Absturz bringen konnte.
- Am Aussehen und an der Bedienung ändert sich nichts. Die Daten bleiben
  unverändert.

## 1.4.1

**Sicherheitsupdate**
- Am 19. Oktober 2026 wurde weltweit bekannt, dass die Schlüssel von acht
  Zertifikaten der Zertifizierungsstelle eMudhra kompromittiert wurden. Damit
  ließen sich Internetverbindungen vortäuschen, wenn eine Software dieser
  Stelle noch vertraut. Wir haben die betroffenen Sicherheitsbausteine
  umgehend aktualisiert, damit chefsachen den Zertifikaten nicht mehr traut.
  Das betrifft die Verbindung der Update-Prüfung.
- Updates wurden auch bisher nur installiert, wenn ihre digitale Signatur
  stimmt. Eine untergeschobene Version hätte also nie installiert werden
  können. Deine Daten waren zu keinem Zeitpunkt betroffen, sie bleiben
  ausschließlich auf deinem Rechner.
- Außerdem haben wir die Werkzeuge aktualisiert, mit denen chefsachen gebaut
  wird, und mehrere bekannte Schwachstellen darin geschlossen. Für die
  fertige App ist daran nichts zu tun, eine neue Funktion kommt nicht dazu.

## 1.4.0

**Kaufmännische Gutschrift**
- Neue Belegart neben Angebot und Rechnung. Zwei Wege dorthin: der Knopf
  „Gutschrift erstellen" auf einer gestellten Rechnung übernimmt Kunde,
  Rechnungsadresse und Positionen (Menge und Betrag dann frei kürzbar), oder
  eine freie Gutschrift ohne Rechnungsbezug über den neuen Menüpunkt
  „Gutschriften".
- Eigener Nummernkreis `GS-{JJJJ}-{lfd:4}`, jahresweise zurücksetzbar wie
  Rechnungen und Angebote. Der Betrag ist negativ. Das Festschreiben läuft wie
  bei einer Rechnung: feste Nummer, danach unveränderbar.
- Ausgabe als PDF/A-3b und als E-Rechnung (XRechnung/ZUGFeRD) mit dem
  Dokumententyp 381, bei einer Gutschrift mit Rechnungsbezug zusätzlich mit
  Verweis auf die Ursprungsrechnung — gegen den amtlichen KoSIT-Validator
  geprüft.
- Eine Erstattung an den Kunden wird wie beim Storno als Zahlung mit negativem
  Betrag erfasst und mindert die Jahresauswertung im Jahr der Auszahlung.
- Das bisherige Vollstorno einer Rechnung bleibt unverändert daneben bestehen.

## 1.3.3

**Firmendaten**
- USt-IdNr. war fälschlich als eigenständiges Pflichtfeld markiert, obwohl
  „Steuernummer oder USt-IdNr." reicht. Betraf Ersteinrichtung und die
  Firmendaten in den Einstellungen. USt-IdNr. hat jetzt keinen
  Pflicht-Marker mehr und einen kurzen Hinweis dazu, wann sie gebraucht
  wird.

**Briefkopf**
- Die eigene Anschrift stand bei aktiver Absenderzeile (Standardeinstellung)
  sichtbar höher als der Empfängername, obwohl beide auf gleicher Höhe
  wirken sollten. Verschiebt sich jetzt passend mit.

## 1.3.2

**Briefkopf**
- Eigene Anschrift und Kontaktdaten (Telefon, Fax, E-Mail) stehen jetzt oben
  auf Höhe der Empfängeranschrift, rechtsbündig und unabhängig vom Logo. Der
  Fuß der Seite zeigt dadurch nur noch Bankverbindung und Steuerangaben,
  nicht mehr doppelt die eigene Anschrift.
- Die Logo-Position „Oben rechts, neben der Anschrift" entfällt dadurch —
  Logo und Anschrift sind jetzt grundsätzlich getrennt. Es bleiben „Oben
  links", „Oben rechts" und „Kein Logo".

**Logohöhe**
- Die maximal einstellbare Logohöhe richtet sich jetzt automatisch nach dem
  oberen Rand, damit das Logo die Empfängeranschrift nicht mehr überlappen
  kann.

**Falz- und Lochmarken**
- Neue Einstellung: Falz- und Lochmarken nach DIN 5008 Form B lassen sich
  auf jeder Seite einblenden, zum Falten und Lochen für Fensterumschläge.

## 1.3.1

**Belegvorlage**
- Vierte Logo-Position „Oben rechts": Das Logo steht jetzt auch spiegelbildlich
  zu „Oben links" zur Verfügung — rechts oben, mit der Firmenanschrift
  unverändert darunter statt daneben.
- Bei „Oben rechts, neben der Anschrift" berührten sich Anschrift und Logo
  bisher ohne Abstand. Jetzt liegt ein kleiner Zwischenraum dazwischen.

**Behobene Fehler**
- Nach „Logo entfernen" schlug jeder weitere Beleg-Export (PDF, ZUGFeRD,
  Zahlungserinnerung, Vorschau) mit einem technischen Fehler fehl. Die
  Einstellung speicherte dafür fälschlich ein leeres statt gar kein Logo.

## 1.3.0

**Fenster**
- Das Fenster startet jetzt maximiert und merkt sich danach Größe, Position
  und ob es maximiert war. Vorher öffnete es immer mit 800 × 600 — für die
  Einstellungen mit ihrer Vorschau und für die Beleglisten zu klein.

**Aktualisierung**
- Neuer Menüpunkt „Nach Updates suchen …" im Programmmenü, direkt unter
  „Über Chefsachen". Bisher ging das nur über die Einstellungen. Wenn keine
  neue Version vorliegt, sagt die App das jetzt auch.

**Rückmeldung beim Speichern**
- Nach „Speichern" erscheint die Bestätigung neben dem Knopf statt am Anfang
  des Abschnitts. Bei den Firmendaten stand sie bisher so weit oben, dass man
  sie nach dem Klick gar nicht zu sehen bekam. Schlägt das Speichern fehl,
  steht das jetzt ebenfalls dort; der Knopf zeigt während des Speicherns, dass
  etwas passiert.

**Behobene Fehler**
- Ein Klick auf „Was ist die XRechnung?" und zurück leerte das gesamte
  Formular. Wer mitten in der Ersteinrichtung nachlas, musste von vorn
  anfangen.
- Der Rundgang bei „Artikel & Leistungen" endete ohne den Schritt zu den
  Kundenpreisen, solange noch kein Artikel angelegt war — also genau dann,
  wenn er am nötigsten war.
- „Noch keine …"-Hinweise sahen auf jeder Liste anders aus. Jetzt überall
  gleich und überall wegklickbar.

## 1.2.0

**Belegvorlage: Vorgaben sind jetzt ablesbar**
- Bei Logohöhe, Girocode-Größe und den Rändern stand im leeren Feld nur der
  erlaubte Bereich, nicht aber der Wert, der ohne eigene Eingabe gilt.
  Jetzt steht die Vorgabe im Feld, der Bereich im Hinweis darunter.

**Akzentfarbe: gezielt einsetzbar**
- Neue Einstellung „Akzentfarbe verwenden für": nur Linien, nur die
  Überschrift oder beides. Vorher färbte die Farbe immer beides — als
  Farbe der Überschrift muss sie dunkel genug bleiben, als reine
  Linienfarbe darf sie beliebig hell sein. Wer nichts umstellt, behält das
  bisherige Aussehen.
- Sechs Farbvorschläge, die auf Papier lesbar bleiben, direkt neben dem
  Farbwähler. Wird die Farbe für die Überschrift benutzt und ist zu hell,
  weist die App darauf hin, bevor die Rechnung beim Kunden blass ankommt.
- Der Rahmen um den Girocode nimmt die Akzentfarbe jetzt ebenfalls an,
  statt fest grau zu bleiben.

## 1.1.1

**Pflichtfeld-Markierung korrigiert**
- Das Zeichen für „nur für den XRechnung-Export nötig" ist jetzt `**` statt
  `†` und steht in der Zeile des Feldnamens, statt darunter umzubrechen.
- Neue Hilfeseite „Was ist die XRechnung?", verlinkt von Leitweg-ID,
  Käuferreferenz, E-Mail und Telefon — erklärt kurz, wofür diese Angaben
  gut sind.

## 1.1.0

**Pflichtfelder sind jetzt gekennzeichnet**
- In allen Formularen zeigt ein `*` an Pflichtfeldern, ob ein Feld beim
  Speichern wirklich verlangt wird, und ein `†`, ob es nur für den
  XRechnung-Export benötigt wird. Eine kurze Legende am Ende jedes
  Formulars erklärt die Zeichen.
- Die eigene Firmenadresse (Straße, PLZ, Ort, Land) und eine
  Kundenadresse müssen jetzt beim Speichern ausgefüllt sein — vorher
  ließen sich leere Adressen speichern, die dann etwa beim PDF- oder
  XRechnung-Export fehlten.
- Für den XRechnung-Export reicht jetzt eine Leitweg-ID oder eine
  Käuferreferenz beim Kunden — vorher verlangte die Prüfung fälschlich
  immer eine Käuferreferenz, selbst wenn schon eine Leitweg-ID
  hinterlegt war.

**Einrichtung**
- Fax ist als optionales Feld ergänzt — fehlte bisher in der
  Einrichtungs-Maske, obwohl es in den Einstellungen schon vorhanden war.

## 1.0.0

**Chefsachen 1.0**
- Die erste stabile Version. An der App selbst ändert sich gegenüber 0.11.1
  nichts — die 1.0 markiert den Stand nach der Umbenennung zu Chefsachen,
  einer gründlichen rechtlichen und sicherheitstechnischen Prüfung und dem
  Start der offiziellen Website mit Download-Möglichkeit.

**Neu rund um die App**
- Offizielle Website mit Beschreibung, Download für macOS und Windows,
  Impressum und Datenschutzerklärung.
- Jedes Release enthält ab jetzt eine Datei `SHA256SUMS.txt`, mit der sich
  die Unversehrtheit der heruntergeladenen Installationspakete prüfen lässt.

## 0.11.1

**Beleg-Layout**
- Der Fuß auf jeder Seite (Anschrift, Steuerangaben, Bankverbindung) klebte
  bei längeren Kontaktangaben fast am unteren Papierrand. Er sitzt jetzt
  mit deutlich mehr Abstand.

**Belegvorlage-Vorschau**
- Die Vorschau in den Einstellungen zeigt jetzt alle Seiten eines längeren
  Musterbelegs, mit „Vor"/„Zurück" darunter — vorher war nur die erste
  Seite zu sehen, und Fließtext, der auf eine zweite Seite rutschte, wirkte
  wie verschwunden.

## 0.11.0

**Neuer Name**
- Die App heißt jetzt **Chefsachen** statt „Kleinunternehmer-Verwaltung" —
  reine Umbenennung, an der Funktionsweise ändert sich nichts. Wer die App
  bereits installiert hat, findet nach dem Update ein neues
  Datenverzeichnis vor (macOS: `~/Library/Application Support/de.chefsachen.app`,
  Windows: `%APPDATA%\de.chefsachen.app`); der bisherige Datenordner unter
  `de.kleinunternehmer.verwaltung` bleibt unangetastet erhalten und lässt
  sich bei Bedarf von Hand in den neuen Ordner kopieren.

## 0.10.2

**Artikel & Leistungen, Eingangsrechnungen**
- Neues Suchfeld, wie schon bei Kunden — findet Artikel nach Nummer oder
  Bezeichnung, Eingangsrechnungen nach Rechnungssteller oder Nummer.
  ⌘F (Strg+F) springt von überall auf der Seite dorthin.

## 0.10.1

**Beleg-Layout**
- Rechnungsnummer, Kundennummer, Datum und Leistungsdatum stehen jetzt als
  klare Tabelle im Kopf, statt als lose Textzeilen.
- Anschrift, Steuerangaben und Bankverbindung stehen jetzt als fester,
  dreispaltiger Fuß auf jeder Seite — vorher als loser Text nach der
  Positionstabelle, wahlweise an zwei einstellbaren Stellen. Die
  Einstellung dafür entfällt entsprechend.

**Girocode**
- Neue, standardmäßig aktive Einstellung: ein SEPA-Girocode (QR-Code zum
  Bezahlen per Smartphone) auf Rechnung und Zahlungserinnerung, sofern
  eine IBAN hinterlegt ist.

**Abschlagsrechnungen**
- Neues optionales Feld „Gesamt-Auftragswert" — weist auf dem Beleg
  zusätzlich auf den Gesamtwert des Auftrags hin, von dem eine
  Abschlagsrechnung nur einen Teil abrechnet.

**Rechnung bei Regelbesteuerung**
- Nettobetrag und Umsatzsteuer stehen jetzt in eigenen, klar lesbaren
  Zeilen vor der Gesamtsumme — statt in einer einzigen, dichten Zeile.
  Die abschließende Zeile heißt „Rechnungsbetrag" und ist deutlicher von
  der Aufschlüsselung darüber abgesetzt.

## 0.10.0

**Umsatzsteuer (Regelbesteuerung)**
- Wer die Kleinunternehmergrenze überschreitet, entfernt in den
  Einstellungen das Häkchen „Kleinunternehmer (§19 UStG)" — neue Belege
  weisen dann die Umsatzsteuer aus. Bereits festgeschriebene Belege
  bleiben unverändert Kleinunternehmer-Belege.
- Der Steuersatz (19 %, 7 % oder 0 %) wird je Artikel gewählt und beim
  Erfassen einer Position eingefroren; Freitextpositionen haben ein
  eigenes Auswahlfeld.
- Die Preise bleiben Bruttopreise: Der Kunde zahlt denselben Betrag wie
  bisher, die enthaltene Umsatzsteuer wird herausgerechnet und auf
  Angebot und Rechnung je Steuersatz aufgeschlüsselt (§ 14 Abs. 4
  Nr. 7–8 UStG). Der Belegeditor zeigt die Aufschlüsselung schon unter
  der Summe.
- XRechnung und ZUGFeRD tragen die Steuer normkonform (Kategorie S bzw.
  Z bei 0 %), geprüft gegen den amtlichen KoSIT-Validator — auch mit
  gemischten Sätzen und bei Stornos.
- Behoben: Der XRechnung-Export ohne USt-IdNr. (nur mit Steuernummer)
  wurde vom amtlichen Validator abgelehnt — die Steuernummer wird jetzt
  zusätzlich als Verkäufer-Kennung mitgeschrieben.
- Belege, die vor Mitte Juli gestellt wurden, behalten nach dem Wechsel
  zur Regelbesteuerung sicher ihren Kleinunternehmer-Status beim
  erneuten Export.

**Rundgang auf jeder Seite**
- Der geführte Rundgang von der Übersicht steht jetzt auf allen Seiten
  bereit: Kunden, Artikel, Angebote, Rechnungen, Eingangsrechnungen,
  Auswertung und Einstellungen. Der Knopf neben dem Seitentitel hebt
  nacheinander die wichtigsten Stellen hervor und erklärt sie kurz.

**Beleg-Vorlage**
- Neue Einstellung „Volle Gitterlinien um jede Zelle der
  Positionstabelle" — bei vielen Positionen hilft das Gitter dem Auge
  beim Zeilen-Halten, wie in einer Buchhaltungstabelle. Ohne Einstellung
  bleibt es bei der bisherigen schlanken Linie.

**Firmendaten**
- Die Logo-Vorschau erschien in die Breite verzerrt; jetzt behält das
  Bild seine Proportionen.

## 0.9.3

**Firmendaten**
- Neues Feld „Fax" — optional, rechtlich nicht vorgeschrieben.
- Das hinterlegte Logo wird jetzt als Bild angezeigt, nicht mehr nur als
  Dateigröße in Worten.

**Beleg-Vorlage und Belege**
- Steht das Logo „Oben rechts, neben der Anschrift", steht die eigene
  Firmenanschrift jetzt tatsächlich daneben. Vorher landete sie am linken
  Seitenrand, weit vom Logo entfernt.
- Telefon, Fax und E-Mail der eigenen Firma erscheinen jetzt auf Angebot
  und Rechnung, sofern gepflegt.
- Die Gesamtsumme steht jetzt exakt unter den Positionssummen — rechtsbündig
  in derselben Spalte, wie in einer Buchhaltungstabelle.

## 0.9.2

**Übersicht**
- Neuer Knopf „Rundgang" neben dem Seitentitel: hebt nacheinander sechs
  Bereiche der Übersicht hervor und erklärt sie kurz — vereinnahmter
  Umsatz, offene Rechnungen, offene Angebote, zuletzt bearbeitete Belege
  und die Kleinunternehmergrenzen.

**Angebote und Rechnungen**
- Der Knopf „Neues Angebot"/„Neue Rechnung" steht jetzt oben neben Suche
  und Statusfilter, wie bei Kunden und Artikeln — vorher stand er
  unterhalb der Tabelle und war auf jeder Seite woanders zu finden.

**Kunden, Artikel, Angebote, Rechnungen**
- Die bestehende Liste bleibt jetzt vollständig ausgeblendet, solange das
  Anlage- oder Bearbeiten-Formular offen ist. Vorher blieb sie sichtbar
  und wirkte wie ein Teil des neuen Eintrags.

## 0.9.1

**Hinweis auf eine neue Version**
- Die Suche nach einer Aktualisierung lief bisher erst, wenn die Seite
  „Einstellungen" geöffnet wurde — obwohl die Beschriftung „beim
  Programmstart" versprach, geschah das nicht von selbst. Jetzt läuft die
  Suche wirklich beim Start, und eine gefundene Aktualisierung meldet sich
  von jeder Seite aus, nicht nur in den Einstellungen.
- Der „Was ist neu?"-Knopf im Hinweis nach einer eingespielten
  Aktualisierung ist entfallen — der Änderungstext steht bereits im
  selben Dialog.

**Übersicht**
- Die Kleinunternehmergrenzen stehen jetzt am Ende der Seite. Offene
  Rechnungen und Angebote ändern sich täglich, die Grenzen selten — der
  tägliche Blick soll nicht erst daran vorbeiscrollen.

## 0.9.0

**Sicherung**
- Der Export unter „Einstellungen → Sicherungen" enthält jetzt neben der
  Datenbank auch das Belegarchiv — alle bereits ausgestellten PDFs,
  XRechnungen und ZUGFeRD-Dateien. Er liegt als Zip vor. Bisher fehlte
  genau das im Export; wer die Datei woandershin kopierte, sicherte ohne
  es zu merken nur die halbe Anwendung.
- Die exportierte Zip lässt sich über „Aus Datei einspielen" auch wieder
  einspielen — für den Ernstfall (Platte defekt, neuer Rechner), ohne von
  Hand Dateien an die richtigen Pfade legen zu müssen.
- Sicherungen enthalten jetzt zuverlässig den aktuellen Stand. Bisher
  konnten die jüngsten Eingaben fehlen, weil sie noch im Zwischenspeicher
  der Datenbank lagen.
- Die Sicherungen-Seite zeigt jetzt an, wann zuletzt „Speichern unter"
  benutzt wurde — oder dass noch nie extern gesichert wurde.

**Auswertung**
- Neue Seite „Auswertung": vereinnahmte Zahlungen eines wählbaren Jahres,
  mit Beleg und Kunde, als Grundlage für den Jahresabschluss. Export als
  CSV mit deutschem Dezimalkomma und Semikolon als Trenner, für Excel und
  die Steuerberater-Zuarbeit.

**Angebote**
- Ein Angebot bekommt beim Anlegen ein Gültigkeitsdatum (Vorgabe 30 Tage,
  einstellbar unter „Einstellungen → Angebote"), jederzeit anpassbar und
  ausgewiesen auf dem PDF. Abgelaufene Angebote verschwinden jetzt von
  selbst aus „Offene Angebote".
- „Als Kopie anlegen" legt zu jedem Angebot oder jeder Rechnung — auch
  einer bereits festgeschriebenen — einen neuen Entwurf mit Kunde, Texten
  und Positionen des Originals an.

**Rechnungen**
- Neuer Export „Zahlungserinnerung": ein PDF mit Rechnungsnummer,
  Fälligkeit, Tagen im Verzug und offenem Betrag, für eine überfällige
  Rechnung mit offenem Betrag. Der Erinnerungstext lässt sich unter
  „Einstellungen → Textbausteine" anpassen.

**Bedienung**
- ⌘N/Strg+N legt auf Kunden, Artikel, Angeboten und Rechnungen einen
  neuen Eintrag an, ⌘F/Strg+F springt ins Suchfeld.

## 0.2.4

Eine kleine Fassung: Sichtbar ist daran nur das Artikelformular, der Rest ist
Wartung an den Tests.

**Artikel anlegen**
- Fehlt die Bezeichnung oder die Einheit, sagt das jetzt die Anwendung selbst —
  unter dem Feld, in der Form, die du von den anderen Meldungen kennst. Vorher
  übernahm das die eingebaute Meldung des Browsers: in der Sprache des Systems,
  in fremdem Aussehen und beim nächsten Klick wieder verschwunden.
- Wer keine Einheit auswählte, bekam „Einheit existiert nicht" zu lesen. Das
  stimmte zwar technisch, beschrieb aber die falsche Lage. Jetzt steht dort
  „Bitte eine Einheit wählen".

## 0.2.3

**Aussehen von Angebot und Rechnung einstellbar**
- Unter „Einstellungen → Belegvorlage" lassen sich Logo (links, rechts neben
  der Anschrift oder gar keins) und seine Höhe, die Absenderzeile, die
  Akzentfarbe, die Spalten „Pos.", „Einheit" und „Einzelpreis", der Ort der
  Bankverbindung sowie die Seitenränder anpassen. Daneben steht eine Vorschau
  mit deinen Firmendaten und deinem Logo; sie folgt dem Formular, du musst also
  nicht speichern, um zu sehen, was du einstellst.
- Nicht einstellbar sind mit Absicht: die Lage des Anschriftfelds (sie folgt
  DIN 5008 — woanders liegt die Anschrift nicht im Umschlagfenster) und die
  Spalten „Bezeichnung" und „Menge" (Pflichtangaben nach § 14 UStG).
- Ohne eigene Einstellung sieht alles aus wie bisher.

**Texte auf dem Beleg**
- Angebot und Rechnung haben jetzt eigene Kopf- und Fußtexte. Beim Überführen
  eines Angebots in eine Rechnung stand dort vorher der Wortlaut des Angebots —
  „anbei erhalten Sie das gewünschte Angebot" auf einer Rechnung.
- Einen Kopftext gab es bisher gar nicht als Vorlage; er blieb leer und musste
  jedes Mal neu geschrieben werden.

**Preise**
- Beim Erfassen einer Position steht jetzt da, welcher Preis gilt: „Kundenpreis
  65,00 € statt 95,50 €" oder „Standardpreis 95,50 € — kein Kundenpreis
  hinterlegt". Bisher erfuhr man das erst, wenn die Position schon in der Liste
  stand.
- Die Positionssumme wird schon vor dem Speichern ausgerechnet.

**Zahlungsziel**
- Ein Zahlungsziel von 0 Tagen ergibt jetzt „Zahlbar sofort ohne Abzug." Vorher
  stand dort „Zahlbar bis <Belegdatum> (0 Tage)".
- PDF und XRechnung formulieren die Zahlungsbedingung gleich; sie nannten
  dieselbe Sache bisher unterschiedlich.

**Klarere Wörter**
- Ein festgeschriebenes Angebot heißt jetzt „Festgeschrieben" statt
  „Versendet". Die Anwendung verschickt nichts — das sagt auch die Rückfrage
  davor, und der Status widersprach ihr.
- „Speichern" unter den Stammdaten meldet „Stammdaten gespeichert" statt
  „Angebot gespeichert". Gespeichert wurde nur diese eine Karte.

**Vor dem Festschreiben**
- Die Rückfrage zeigt jetzt Kunde, Positionen, Summe sowie Kopf- und Fußtext.
  Danach lässt sich nichts mehr ändern, und beim Klicken hat man die Texte
  nicht vor Augen.

**Kleinigkeiten**
- Der Hinweis nach einer Aktualisierung zeigt die Änderungen jetzt gesetzt
  statt mit Sternchen und Bindestrichen im Text.
- Das Protokoll hält fest, was die Suche nach einer Aktualisierung ergeben hat.
  „Auf dem neuesten Stand" stimmt immer — bezogen auf das, was die Abfrage zu
  sehen bekam.

## 0.2.2

**Behoben: Schaltflächen ließen sich nicht anklicken**
- Bei schmalem Fenster schob eine breite Tabelle die ganze Seite über den
  rechten Rand hinaus. Die Schaltflächen darüber standen dann außerhalb des
  Fensters: sichtbar nur nach seitlichem Schieben, und ein Klick darauf traf
  ins Leere — ohne jede Meldung. Am deutlichsten beim Festschreiben eines
  Angebots mit mehreren Positionen. Eine zu breite Tabelle bekommt jetzt einen
  eigenen Schiebebereich, alles andere bleibt im Fenster.

**Erste Schritte**
- Die Übersicht führt nach der Ersteinrichtung weiter: erster Kunde, erster
  Artikel, erstes Angebot oder erste Rechnung. Die Kachel verschwindet, sobald
  alles steht.

**Kundenpreise**
- Sie öffnen sich jetzt in einem eigenen Fenster, statt die Artikeltabelle
  mitten entzwei zu klappen. Das Eingabeformular erscheint erst, wenn du einen
  Preis hinzufügen willst.
- Ein Kundenpreis lässt sich entfernen. Bisher ließ er sich nur anlegen.
- Das Gültig-ab-Datum steht deutsch da statt in der Form „2026-01-01". Ohne
  Datum steht „sofort".
- In der Artikelliste haben die Kundenpreise eine eigene, sortierbare Spalte.

**Einheitlichere Oberfläche**
- Schaltflächen kleben nicht mehr am darüberliegenden Eingabefeld und stehen
  auf allen Seiten gleich.
- „Neuer Kunde" öffnet das Formular immer. Bisher schloss derselbe Knopf es
  wieder, ohne das anzuzeigen; geschlossen wird jetzt über „Abbrechen".

## 0.2.1

**Ersteinrichtung**
- Die Angaben werden schon nach dem ersten Schritt geprüft, nicht erst am Ende.
  Ein Tippfehler in der IBAN schickte dich vorher nach fünf Schritten zurück
  an den Anfang.
- Eine Fehlermeldung verschwindet, sobald du das Feld korrigierst. Sie blieb
  bisher stehen und ließ offen, ob die Korrektur angekommen ist.
- Beim Gründungsjahr sind keine unsinnigen Werte mehr möglich.

**Menü und Aktualisierung**
- Das Programmmenü ist auf Deutsch, mit „Einstellungen …" (⌘,) und einem
  „Bearbeiten"-Menü — damit funktionieren unter macOS auch Kopieren und
  Einsetzen per Tastatur wieder.
- Unter „Einstellungen → Programmversion" lässt sich abschalten, dass beim
  Start nach einer Aktualisierung gesucht wird.
- Nach einer Aktualisierung erscheint einmalig ein Hinweis, was sich geändert
  hat, mit einem Verweis auf die vollständige Liste.
- Beim Installieren entfällt der englische Lizenzdialog.

## 0.2.0

Die erste Fassung, die sich selbst aktualisieren kann.

**Rechnungen und Angebote**
- Die Rechnungsanschrift steht jetzt an der genormten Stelle (DIN 5008) und
  liegt damit im Sichtfenster eines gewöhnlichen Umschlags.
- Statt „Zahlungsziel: 14 Tage" steht ein konkretes Datum auf der Rechnung.
- Positionen sind durchnummeriert, lassen sich nachträglich ändern und
  umsortieren.
- Eine Rechnungskorrektur verweist auf die ursprüngliche Rechnung.
- Rechnungsanschrift und Ansprechpartner sind je Beleg wählbar.
- Die Summe einer Position steht schon beim Eintippen da.

**Suchen und Finden**
- Rechnungen und Angebote lassen sich nach Nummer oder Kundenname durchsuchen,
  nach jeder Spalte sortieren und seitenweise durchblättern.
- Die Artikelauswahl im Beleg hat eine Tipphilfe.

**Kleinunternehmerregelung**
- Neue Übersichtsseite mit den Umsatzgrenzen nach § 19 UStG und einer
  Erläuterung, was ein Überschreiten kostet.

**Sicherheit der Daten**
- Bei jedem Start entsteht eine Sicherung; die zehn jüngsten bleiben erhalten.
- Sicherungen lassen sich aus der Anwendung heraus zurückspielen und an einen
  selbst gewählten Ort speichern.
- Vor dem Verwerfen ungespeicherter Eingaben wird gefragt — auch beim Schließen
  des Fensters.

**Sonstiges**
- Alles lässt sich ohne Maus bedienen.
- Ein Protokoll unter „Einstellungen → Programmversion" hilft bei der
  Fehlersuche. Es enthält keine Kunden- oder Rechnungsdaten.

## 0.1.0

Erste Fassung.
