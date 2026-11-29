# Versionshistorie

## 0.29.0 · Vierteldrehung für schmale Restflächen

Beim Anordnen der Auswahl oder der ganzen Platte kann das Studio ein Teil um 90° drehen, wenn es in seiner bisherigen Ausrichtung keinen Platz findet. Die Option ist beim Start ausgeschaltet. Neigung und CAD-Parameter bleiben erhalten. Die Suche verwendet XY-Hüllboxen und probiert bereits platzierte Teile nicht erneut in anderer Lage. Das Beispiel **Schmale-Restflaeche.r3dp** und das eingebettete Hilfekapitel **Druckplatte belegen** zeigen die Bedienung.

## 0.28.0 · Auswahl auf der Platte anordnen

Markierte Körper lassen sich einzeln in freie Bereiche einer teilbelegten Druckplatte setzen. Die Suche berücksichtigt gedrehte XY-Hüllboxen, Abstand und Profilsperrzonen. Alle Änderungen bilden einen Rückgängig-Schritt. Automatische Drehung und konturbasierte Verschachtelung bleiben offen.

## 0.27.0 · Verjüngte Polygonextrusionen als STEP

Die STEP-Ausgabe übernimmt den Endfaktor aus der Extrusion oder geschlossenen Linienskizze. Vorschau und Export berechnen die Endkontur gemeinsam. Gekrümmte Profilkanten, Innenkonturen und allgemeiner STEP-Import bleiben offen.

## 0.26.0 · Geschlossene Polygonprofile als STEP

Extrusionen und gelöste Linienskizzen mit konstantem Querschnitt erhalten gemeinsame Kanten und ebene CAD-Flächen. Das geneigte L-Profil liegt als bearbeitbares Projekt und STEP-Beispiel bei. Allgemeine STEP-Eingabe, gekrümmte Konturen und Endskalierung ungleich 1 stehen aus.

## 0.25.0 · Vollquader als STEP

Quader exportieren sechs ebene Außenflächen. Das geneigte Referenzmodell misst 24 × 16 × 19 mm. Allgemeine Profilextrusionen und STEP-Import sind offen.

Öffne **examples/modelle/STEP-Auswahl.r3dp**. Klicke im Objektbaum auf das Rohr und mit **Umschalt + Klick** auf den Bohrquader. Wähle **Datei → CAD-Körper als STEP exportieren … → Nur Auswahl (2 Objekte)**. Gib einen Pfad mit der Endung **.step** oder **.stp** an und bestätige. Die exportierten Körper behalten ihre Namen und Plattenkoordinaten. Der unmarkierte Quader bleibt im Projekt. **Gesamte Platte** ist beim Öffnen des Dialogs voreingestellt.

# 0.23.0 · Druckplatte als STEP exportieren

Öffne **examples/modelle/STEP-Platte.r3dp** und verschiebe oder dupliziere ein Teil. Wähle **Datei → CAD-Körper als STEP exportieren …**. Das Studio schreibt alle Körper des Projekts mit ihren Objektnamen und ihrer aktuellen Lage in eine lokale STEP-Datei. Die Teile bleiben einzeln lesbar. Auch Kopien mit gleichem Namen bleiben eigenständige Körper.

# 0.22.0 · Bohrquader als STEP exportieren

Ein einzelner Bohrquader lässt sich mit frei einstellbarer Breite, Tiefe, Höhe und mittiger Durchgangsbohrung offline als STEP exportieren. Position und Drehung bleiben erhalten.

# 0.21.0 · Rohre als STEP exportieren

Der Offline-Export erhält die Durchgangsbohrung eines parametrischen Rohrs, seine Maße und die Plattenlage. Referenzprojekt und Anleitung sind enthalten.

# 0.20.0 · Kreiszylinder als STEP exportieren

Analytischer Export inklusive Plattenposition und Drehung, mit Beispielprojekt, deutscher F1-Hilfe und unabhängiger Geometrieabnahme.

# 0.19.0 · Freie Schnittebene

Die Schalenvorschau erlaubt beliebige Richtungen über zwei Winkel in Grad. F1 erklärt die Winkel und den angezeigten Normalabstand.

# 0.18.0 · Senkrechte Schalenschnitte

Seitliche und frontale Schnittvorschau mit absoluter Plattenkoordinate, ausgerichteter Vorschaukamera und deutscher F1-Hilfe.

# 0.17.0 · Innenraum einer Schale im Schnitt prüfen

Für die oberste Aushöhlung zeigt die 3D-Vorschau den Hohlraum und die Materialfläche bei einer wählbaren Höhe. Übernehmen verwendet die vollständige Schale.

# 0.16.0 · Kantenbearbeitung vor der Übernahme vergleichen

Im Inspektor lässt sich der Entwurf berechnen und aus gleicher Blickrichtung mit dem bisherigen Körper vergleichen. Esc führt zu den Eingaben zurück. F1 erklärt die Vorschau offline.

# 0.15.0 · Kanten für Fasen und Rundungen anklicken

Der Kantenquader zeigt die direkte Bindung einer scharfen Kante in der 3D-Ansicht. Die markierte Kante lässt sich mit Anfangsmaß, Endmaß und Facettenzahl bearbeiten.

# 0.14.0 · Öffnungsfläche im Modell anklicken

Der Inspektor zeigt den Außenkörper einer Aushöhlung in einer eigenen Auswahlansicht. Ein Klick auf eine sichtbare Fläche bindet sie an den Entwurf. F1 erklärt die Auswahl offline.

# 0.13.0 · Schräge Öffnungsflächen

Ebene Flächen am Außenkörper lassen sich geometrisch als Öffnung einer Schale binden. Die Keilschale zeigt die Anwendung auf einer Schräge. Die F1-Hilfe findet CAD-Themen auch in Handbüchern mit Windows-Zeilenenden.

# 0.12.2 · Kurze Tastenkombinationen

Auswahl, Duplizieren, Rückgängig, Wiederholen und Speichern berücksichtigen die beim Tastendruck gehaltene Befehlstaste, auch wenn beide Tasten vor dem nächsten Bild losgelassen werden.

# 0.12.1 · Windows-Projekte öffnen

Der Installer registriert R3DP für „Öffnen mit“ und verwendet die Cargo-Paketversion in der Windows-Programmliste.

# 0.12.0 · 22. November 2026

Treibendes Radiusmaß für Dreipunkt-Kreisbögen und Beispiel Bogenlasche.

# 0.11.0 · 22. November 2026

Innenwinkel im Skizzeninspektor über drei Kontrollpunkte setzen, durch Anklicken der Gradzahl bearbeiten und im Projekt speichern.

# 0.10.0 · 22. November 2026

- Geometrisch gebundene Kanten für Fasen und Rundungen mit Anfangs- und Endmaß. Die Zuordnung übersteht geänderte Netznummern und achsenweise Größenänderungen bei unveränderter normierter Geometrie.
- Sechs lokale Öffnungsseiten für Hohlkörper. Fehlende oder getrennte Öffnungsflächen werden gemeldet.
- Beispiel einer seitlich offenen Schale. Drei zusätzliche Regressionstests zu Größenänderung, fehlendem Bezug und Projekt-Rundlauf.

# 0.9.0

- Grafische Abstandsmaße in Skizzenextrusionen und skizzierten Sweep-Pfaden. Bestehendes Maß über seine Zahl wählen oder zwei Punkte für ein Maß anklicken.
- Segmente und Bedingungen behalten ihre Zuordnung beim Einfügen von Kontrollpunkten. Eine Meldung benennt beim Entfernen eines benutzten Punkts das betroffene Segment oder die Bedingung.
- Parametrische Beispiellasche, integrierte Anleitung und vier neue Regressionstests.

# 0.8.0 · 21. November 2026

- Kontextbezogene Offline-Hilfe über F1 und Hilfeschaltflächen.
- Durchsuchbares Handbuch mit Kapitelauswahl. Bearbeitungsdialoge behalten ihren Zustand.

# 0.7.0 · 21. November 2026

- Bidirektionale Skizzenbedingungen für freie und fixierte Punkte, lokale U-/V-Richtung, gleiche Länge und Rechtwinkligkeit. Kompatibler Rechenweg für bestehende Skizzen.
- Bemaßte Beispielplatte mit parametrisierter Extrusion.
- Lokale Autosicherung im 30-Sekunden-Takt und Wiederherstellung als Projektkopie.
- ASCII-STL-Export und ASCII-PLY-Import und -Export. Sieben zusätzliche Tests.

# 0.6.0 · 21. November 2026

- Rechteck- und Kreismuster mit Vorschau, auslassbare Kopien, Ausrichten, Verteilen und wiederholte XY-Schritte.
- Netzimport für binäre und ASCII-STL, OBJ und einfache Modell-3MF.
- Schrift und geschlossene SVG-Konturen als Relief oder Gravur. Parametrisches Gehäuse mit passendem Deckel.
- Fünf neue Regressionstests für Layout, Dateiaustausch und Geometrie.

# Änderungshistorie

## 0.5.0 · Offline-Schichtplanung

Eigene Rust-Linienfüllung mit Löchern und wechselnder Richtung, vollständiger SVG-Schichtexport und lokaler CLI-Auftrag für P1S-Druckdateien. Die SimplyPrint-Verknüpfung in der Oberfläche entfällt auf Wunsch nach rein lokalem Betrieb.

## 0.4.0 · 20. November 2026

- Druckvorbereitung mit vier Reitern, horizontaler Schnittansicht, lokalen P1S-Vorlagen, Filamentzuordnung und vier Prozessparametern.
- Neuer Bambu-Projektexport und Start der separat installierten Desktopsoftware. Browserzugang zum SimplyPrint-Angebot.
- Vier zusätzliche Regressionstests und reproduzierbare Abnahme mit der offiziellen CLI.

## 0.3.0

- Direkte XY-Verschiebung auf der Greifhöhe des Mauszeigers, Rasterfang, Mehrfach- und Rahmenauswahl.
- Interne Zwischenablage, Gruppen duplizieren, Druckbett automatisch anordnen und freie Bereiche mit Kopien füllen.
- Drei zusätzliche Platzierungstests sowie grafischer Abnahmetest für Auswahl, Ziehen, Kopie und Undo.

## 0.2.0 · 20. November 2026

- Oberfläche an die SVG-Vorlage angepasst. Links liegen acht Werkzeuggruppen, rechts der Objektinspektor, die Modellprüfung und der direkte 3MF-Export.
- R3DP-v2-Featurebaum mit v1-Migration, Kontrollpunkteditor, Arbeitsebenen, gerichteten Bedingungen, Maßvariablen und arithmetischen Beziehungen.
- Sweep, Loft mit Zwischenprofilen und Führungsversatz, Extrusion, Rotation, Shell, ebener Schnitt, Vereinigung, Differenz, Schnittmenge und Bearbeitung konvexer Kanten.
- Gitterverformung, Netzglättung, Unterteilung, lokale Änderungen, Flächenverbund und vorbereitete Netzreparatur.
- Acht Haken-Voreinstellungen, frei auflösbare Konstruktion und Wandhaken-Abnahme in R3DP, STL und 3MF. Linux- und Windows-Builds aktualisiert.

## 0.1.0 · 20. November 2026

Erster auslieferbarer Stand des Grundsystems und des parametrischen Modell- und Exportablaufs.

- Native Rust-Oberfläche, GPU-3D-Ansicht, orthografische und perspektivische Kamera, sieben feste Ansichten, Zoom, Orbit, Verschieben und Fokussieren.
- Druckbett, X/Y/Z-Achsen, Sperrfläche und parametrierbares Raster. Helle und dunkle Oberfläche sowie wählbare Kürzel.
- Sieben Körpergeneratoren, Auswahl per Sichtstrahl oder Objektliste, editierbare Maße, Farbe, Position und Drehung. Kopie, Löschen, Zentrieren, Absenken und Undo/Redo.
- R3DP-v1-Projekte, konfigurierbares P1S-Profil sowie Export von binärem STL, OBJ und Standard-3MF.
- Abnahmemodelle, Rust-Tests, Windows-Build-Skript, portabler Build und NSIS-Paket.
