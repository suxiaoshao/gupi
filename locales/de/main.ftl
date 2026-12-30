app-title = Gupi
menu-settings = Einstellungen
menu-show-main = Hauptfenster
menu-quit = Gupi beenden
startup-welcome = Willkommen bei Gupi
temporary-setup-required = Richte Gupi zuerst in den Einstellungen ein, um ein temporäres Gespräch zu starten.
startup-checking = Wird geprüft …
startup-quitting = Vorgänge werden abgeschlossen …
settings-pi-command = Pi-Programm
settings-path-help = Leer lassen, damit pi automatisch gefunden wird, oder einen absoluten Programmpfad ohne Argumente eingeben.
settings-theme = Erscheinungsbild
settings-language = Sprache
settings-save-pi = Pi-Pfad speichern
settings-reload = Neu laden
settings-write-current = Übernommene Einstellungen auf den Datenträger schreiben (Entwurf behalten)
theme-system = System
theme-light = Hell
theme-dark = Dunkel
language-system = System
language-english = English
language-chinese = 简体中文
recovery-config-title = Konfiguration erfordert Aufmerksamkeit
recovery-startup-title = Gupi konnte nicht gestartet werden
error-instance-startup = Überprüfe die Berechtigungen des Konfigurationsordners oder schließe andere laufende Gupi-Instanzen und versuche es erneut.
recovery-pi-title = Pi einrichten
recovery-confirm = Fortfahren? Beim Neuladen wird dein Entwurf nur bei Erfolg verworfen. Beim Zurücksetzen wird zuerst eine Sicherung erstellt.
recovery-backup = Sicherung
error-config-read = Die Konfiguration konnte nicht gelesen werden. Prüfe Speicherort und Berechtigungen und lade sie dann neu.
error-config-parse = Die Konfiguration ist ungültig. Lade eine korrigierte Datei neu oder sichere die aktuelle Datei und setze sie zurück.
error-config-validation = Gib einen Programmnamen oder einen absoluten Programmpfad ohne Argumente ein.
error-config-write = Speichern fehlgeschlagen. Entwurf und übernommene Einstellungen bleiben erhalten. Prüfe die Konfigurationsdatei und versuche es erneut.
error-pi-probe = Pi konnte nicht überprüft werden. Prüfe den Programmpfad und die Node-Umgebung und versuche es erneut.
action-check-pi = Pi erneut prüfen
action-reset = Sichern und zurücksetzen
action-confirm = Bestätigen
action-cancel = Abbrechen
action-save = Speichern
home-ready = Pi ist verfügbar
home-description = Diese Version bietet die Einrichtung der Umgebung und Desktop-Einstellungen. Unterstützung für Gespräche ist für die nächste Ausbaustufe geplant.
action-locate = Konfigurationsordner anzeigen
action-show-in-folder = In Ordner anzeigen
error-pi-timeout = Pi hat die Versionsprüfung nicht innerhalb von 15 Sekunden abgeschlossen.
error-pi-output = Pi hat mehr Ausgabe zurückgegeben, als bei einer Versionsprüfung zulässig ist.
error-pi-version = Pi wurde nicht erfolgreich beendet oder hat keine gültige Version zurückgegeben.
error-log = Dateiprotokollierung ist nicht verfügbar. Prüfe Protokollordner und Berechtigungen.

setup-tagline = Dein natives Desktop-Zuhause für Pi
setup-intro = Eine kurze Einrichtung für den Einstieg.
setup-start = Los geht's
setup-language-title = Fühl dich zu Hause
setup-search-language = Sprachen suchen …
setup-system-language = Systemsprache: { $language }
setup-appearance-title = Gestalte es nach deinem Geschmack
setup-color-mode = Farbmodus
setup-system-accent = Systemakzent
setup-pi-title = Pi verbinden
setup-pi-step = Pi-Einrichtung
setup-pi-help = Jetzt eine lokale Pi-Installation prüfen oder diese Seite überspringen und Pi später einrichten.
setup-check-pi = Pi prüfen
setup-back = Zurück
setup-next = Weiter
setup-finish = Einrichtung abschließen
setup-saving = Wird gespeichert …
light-themes = Helle Designs
dark-themes = Dunkle Designs

# Conversation workspace
conversation-new = Neues Gespräch
conversation-sidebar = Gesprächsseitenleiste
conversation-history = Gesprächsverlauf
conversation-restoring = Entwürfe werden wiederhergestellt …
conversation-discovering = Gespräche werden gesucht … { $count } Dateien
conversation-read-progress = { $completed } / { $total } Dateien gelesen
conversation-refresh-progress = { $completed } / { $total } Dateien werden aktualisiert
conversation-project = Arbeitsordner auswählen
conversation-project-search-placeholder = Projekte suchen
conversation-project-search-empty = Keine passenden Projekte
conversation-open-folder = Ordner öffnen…
conversation-untitled = Unbenanntes Gespräch
conversation-idle = Inaktiv
conversation-loading = Sitzung wird geöffnet
conversation-running = Wird ausgeführt
conversation-failed = Fehler erfordert Aufmerksamkeit
conversation-waiting = Wartet auf Eingabe
conversation-search = Gespräche durchsuchen
conversation-refresh = Sitzungen aktualisieren
conversation-actions = Sitzungsaktionen
conversation-sidebar-new = Neues Gespräch…
conversation-sidebar-projects = Projekte
conversation-sidebar-refresh = Gesprächsliste aktualisieren
conversation-sidebar-project-new = Neues Gespräch in diesem Projekt
conversation-sidebar-project-actions = Projektaktionen für { $project }
conversation-sidebar-session-actions = Aktionen für das Gespräch { $session }
conversation-sidebar-show-project = Projektordner anzeigen
conversation-sidebar-copy-project-path = Projektordnerpfad kopieren
conversation-sidebar-show-session = Sitzungsdatei anzeigen
conversation-sidebar-copy-session-path = Pfad der Sitzungsdatei kopieren
conversation-sidebar-expand-project = Projektgespräche aufklappen
conversation-sidebar-collapse-project = Projektgespräche zuklappen
conversation-sidebar-collapse-keep-current = Andere Gespräche zuklappen und das aktuelle behalten
conversation-sidebar-project-unread =
    { $count ->
        [one] Ein ungelesenes Gespräch
       *[other] { $count } ungelesene Gespräche
    }
conversation-show-sidebar = Sitzungsseitenleiste anzeigen
conversation-hide-sidebar = Sitzungsseitenleiste ausblenden
conversation-scan-failed = Gesprächskatalog konnte nicht geladen werden
conversation-search-placeholder = Namen, Nachrichten oder Projektpfade durchsuchen
conversation-search-empty = Keine passenden Gespräche
conversation-rename = Umbenennen …
conversation-delete = In den Papierkorb verschieben
conversation-delete-failed = Das Gespräch konnte nicht gelöscht werden. Prüfen Sie die Details, bevor Sie es erneut versuchen.
conversation-copy-path = Pfad kopieren
conversation-clone = Gespräch duplizieren
conversation-export = Gespräch als HTML exportieren …
conversation-exported = Gespräch exportiert nach { $path }
conversation-stop = Generierung stoppen
conversation-stopping = Wird gestoppt…
conversation-stop-failed = Die Generierung konnte nicht gestoppt werden.
conversation-close-run = Laufzeit schließen
conversation-show-less = Liste einklappen
conversation-show-more = { $count } weitere anzeigen
conversation-continue = Ab hier fortsetzen
conversation-fork = Gespräch ab hier abzweigen
conversation-preview = Anderer Zweig wird in der Vorschau angezeigt
conversation-return-current = Zum aktuellen Zweig zurückkehren
conversation-welcome = Gespräch beginnen
conversation-welcome-project = Was möchtest du in { $project } tun?
conversation-empty-history = In diesem Gespräch gibt es noch keine Nachrichten.
conversation-bottom = Nach unten springen
conversation-copy = Kopieren
conversation-compaction = Zusammenfassung der Kontextkomprimierung
conversation-branch-summary = Zweigzusammenfassung
conversation-working = Wird bearbeitet …
conversation-process = Prozess anzeigen
conversation-details = Details umschalten
tool-detail-offset = Startzeile:
tool-detail-line-limit = Angeforderte Zeilenanzahl:
tool-detail-timeout = Zeitüberschreitung (Sekunden):
tool-detail-output = Ausgabe
tool-detail-input = Eingabe
tool-detail-additional = Weitere Informationen
tool-detail-error = Fehler
tool-detail-glob = Dateimuster:
tool-detail-ignore-case = Groß-/Kleinschreibung ignorieren:
tool-detail-literal = Wörtliche Suche:
tool-detail-context = Kontextzeilen:
tool-detail-result-limit = Angeforderte Ergebnisanzahl:
tool-detail-old-text = Angeforderter Originaltext
tool-detail-new-text = Angeforderter Ersatztext
tool-detail-truncated = Pi hat diese Ausgabe gekürzt; der angezeigte Inhalt ist unvollständig.
tool-detail-lines-truncated = Pi hat einige Ergebniszeilen gekürzt.
tool-detail-match-limit = Trefferlimit erreicht:
tool-detail-results-limited = Ergebnislimit erreicht:
tool-detail-entries-limited = Limit für Verzeichniseinträge erreicht:
tool-detail-full-output = Vollständige Ausgabedatei:
tool-detail-full-output-error = Die vollständige Ausgabe konnte nicht gespeichert werden.
tool-detail-image-unavailable = Dieses Bild kann nicht angezeigt werden.
conversation-role-user = Nachricht des Nutzers
conversation-role-assistant = Nachricht des Assistenten
conversation-role-tool = Werkzeugergebnis
conversation-event = Sitzungsereignis
conversation-close-history = Gesprächsverlauf schließen
conversation-source = Quelldatei der Sitzung anzeigen
conversation-reconnect = Erneut verbinden
conversation-interrupted = Lauf gestoppt; vorhandener Inhalt bleibt erhalten.
conversation-no = Nein
conversation-submit = Absenden
conversation-input = Nachricht schreiben
composer-placeholder = Nachricht — / für Befehle, @ für Dateien
conversation-model = Modell
conversation-load-options = Mit Pi verbinden, um Modelle zu laden
conversation-thinking = Denkstufe
conversation-unknown = Nicht verfügbar
conversation-context = Kontext des aktuellen Ausführungszweigs
conversation-auto-compaction = Automatische Komprimierung
conversation-on = Ein
conversation-off = Aus
conversation-tokens = Eingabe / Ausgabe gesamt
conversation-cache = Cache-Lesen / -Schreiben gesamt
conversation-cache-hit = Letzte Cache-Trefferrate
conversation-cost = Von Pi gemeldete Kosten
conversation-statistics = Nutzungsstatistik
conversation-send = Senden (Enter); Alt+Enter reiht eine Folgeaufgabe ein
conversation-sending = Wird gesendet …
conversation-graph-current = Aktuell
conversation-graph-preview = Vorschau
conversation-graph-left = Spuren links anzeigen (oder horizontal scrollen)
conversation-graph-right = Spuren rechts anzeigen (oder horizontal scrollen)
conversation-graph-reveal = Ausgewähltes Element anzeigen
conversation-graph-column = Graph
conversation-graph-message = Nachricht
conversation-catalog-empty = Noch keine Gespräche

conversation-thinking-content = Denkvorgang
conversation-thinking-running = Denkt …
conversation-tool-group = Werkzeugaufrufe ({ $count })
conversation-tool-group-read = Dateien gelesen ({ $count })
conversation-tool-group-bash = Befehle ({ $count })
conversation-tool-group-search = Projektsuchen ({ $count })
conversation-tool-group-edit = Dateiänderungen ({ $count })
conversation-tool-line = { $action } { $summary }
conversation-tool-action-read =
    { $state ->
        [running] Liest
        [complete] Gelesen
        [failed] Lesen fehlgeschlagen
       *[unfinished] Lesen nicht abgeschlossen
    }
conversation-tool-action-write =
    { $state ->
        [running] Schreibt
        [complete] Geschrieben
        [failed] Schreiben fehlgeschlagen
       *[unfinished] Schreiben nicht abgeschlossen
    }
conversation-tool-action-edit =
    { $state ->
        [running] Bearbeitet
        [complete] Bearbeitet
        [failed] Bearbeiten fehlgeschlagen
       *[unfinished] Bearbeiten nicht abgeschlossen
    }
conversation-tool-action-bash =
    { $state ->
        [running] Führt aus
        [complete] Ausgeführt
        [failed] Befehl fehlgeschlagen
       *[unfinished] Ausführung nicht abgeschlossen
    }
conversation-tool-action-search =
    { $state ->
        [running] Textsuche läuft
        [complete] Textsuche abgeschlossen
        [failed] Textsuche fehlgeschlagen
       *[unfinished] Textsuche nicht abgeschlossen
    }
conversation-tool-action-find =
    { $state ->
        [running] Dateisuche läuft
        [complete] Dateisuche abgeschlossen
        [failed] Dateisuche fehlgeschlagen
       *[unfinished] Dateisuche nicht abgeschlossen
    }
conversation-tool-action-list =
    { $state ->
        [running] Listet Verzeichnis auf
        [complete] Verzeichnis aufgelistet
        [failed] Auflisten des Verzeichnisses fehlgeschlagen
       *[unfinished] Verzeichnis nicht vollständig aufgelistet
    }
conversation-tool-action-other =
    { $state ->
        [running] Ruft { $name } auf
        [complete] { $name } aufgerufen
        [failed] Aufruf von { $name } fehlgeschlagen
       *[unfinished] Aufruf von { $name } nicht abgeschlossen
    }

conversation-processed = Bearbeitungsdauer: { $duration }
conversation-processed-failed = Fehlgeschlagen nach { $duration }
conversation-processed-stopped = Gestoppt nach { $duration }
conversation-copied = Kopiert
conversation-copy-failed = Kopieren fehlgeschlagen. Bitte versuche es erneut.
conversation-usage-title = Nutzung dieser Anfrage
conversation-usage-model = Modell
conversation-usage-request-model = Angefragtes Modell
conversation-usage-response-model = Antwortmodell
conversation-usage-response-indicator = Antwort { $model }
conversation-usage-provider = Anbieter
conversation-usage-input = Eingabetokens
conversation-usage-output = Ausgabetokens
conversation-usage-cache-read = Aus dem Cache gelesene Tokens
conversation-usage-cache-write = In den Cache geschriebene Tokens
conversation-usage-total = Tokens gesamt
conversation-usage-cost = Kosten

composer-context-used = Verwendete Tokens
composer-context-limit = Kontextkapazität
composer-context-percent = Genutzter Kontext
composer-token-input = Eingabetokens gesamt
composer-token-output = Ausgabetokens gesamt
composer-token-cache-read = Aus dem Cache gelesene Tokens gesamt
composer-token-cache-write = In den Cache geschriebene Tokens gesamt
composer-token-usage = Tokenverbrauch der Sitzung

conversation-model-search = Modelle suchen …
conversation-model-empty = Keine passenden Modelle
conversation-thinking-off = Aus
conversation-thinking-minimal = Minimal
conversation-thinking-low = Niedrig
conversation-thinking-medium = Mittel
conversation-thinking-high = Hoch
conversation-thinking-xhigh = Sehr hoch
conversation-thinking-max = Maximum

conversation-model-reasoning = Schlussfolgern
conversation-model-vision = Bildverarbeitung

conversation-history-reply = Antwort des Assistenten
conversation-history-brief = Kurz: Nutzernachrichten und abschließende Antworten
conversation-history-detailed = Ausführlich: Nachrichten, Werkzeuge und Zusammenfassungen
conversation-history-progress = Fortschritt des Assistenten
conversation-history-thinking = Denkvorgang
conversation-history-calls = Werkzeugaufrufe
conversation-history-failed = Ausführung fehlgeschlagen
conversation-history-stopped = Unterbrochen
conversation-history-empty = Antwort ohne Text
composer-model-thinking = Modell und Denkstufe
composer-model-refresh = Modelle und Denkstufen neu laden
composer-thinking-unavailable = Nicht unterstützt
composer-model-loading = Modelle werden geladen …
composer-thinking-loading = Denkstufen werden geladen …
composer-model-confirming = Modelleinstellungen werden bestätigt …
composer-stats-loading = Nutzungsdaten werden geladen …
composer-stats-retry = Nutzungsdaten erneut laden
conversation-checking-file = Gesprächsdatei wird geprüft …
conversation-connecting = Verbindung zu Pi wird hergestellt …
conversation-history-loading = Gesprächsverlauf wird geladen …
conversation-history-refreshing = Gesprächsverlauf wird aktualisiert …
conversation-fork-options-loading = Abzweigungsoptionen werden geladen …
conversation-fork-options-retry = Abzweigungsoptionen erneut laden
history-canvas-zoom-in = Vergrößern
history-canvas-zoom-out = Verkleinern
history-canvas-fit = Baum einpassen (0)
history-canvas-current = Ausführungsknoten suchen
history-canvas-expand = { $count } Knoten erweitern
history-canvas-collapse = { $count } Prozessknoten einklappen, Navigationsmarkierungen beibehalten
history-canvas-empty = Keine Verlaufsknoten zum Anzeigen
history-canvas-help = Gesprächsbaum: Scrollen oder ziehen zum Verschieben, Pinch oder Plus/Minus zum Zoomen, Pfeiltasten zur Auswahl, Enter zur Vorschau, E zum Erweitern des nächsten Abschnitts

history-view-tree = Baum
history-view-list = Liste
history-level-brief = Kurz
history-level-detailed = Ausführlich
history-level-all = Alle
history-level-all-description = Alle: einschließlich Einstellungen, Kennzeichnungen und eigener Einträge
history-scope-all = Alle Zweige
history-scope-branch = Nur dieser Zweig
history-model-change = Modelländerung
history-thinking-change = Änderung der Denkstufe
history-session-info = Änderung der Sitzungsinformationen
history-label-change = Änderung der Kennzeichnung
history-custom-record = Eigener Eintrag


history-content = Inhalt
history-range = Umfang

command-palette = Befehlspalette
command-focus-input = Eingabefeld fokussieren
command-model = Modell und Denkstufe auswählen …
command-copy-last-answer = Letzte Antwort kopieren
command-compact = Kontext komprimieren
conversation-compacting = Kontext wird komprimiert …
command-history-description = Verlauf anzeigen oder eine Nutzernachricht zum Abzweigen auswählen
command-show-history = Verlauf anzeigen
command-hide-history = Verlauf ausblenden
command-current-session = Aktuelle Sitzung:
command-unavailable = Im aktuellen Zustand nicht verfügbar
command-target-changed = Dieses Gespräch ist nicht mehr verfügbar. Wähle ein anderes Gespräch aus.
command-scanning = Gespräche werden geladen …
command-loading = Pi-Befehle werden geladen …
command-no-matches = Keine passenden Pi-Befehle
conversation-reconnect-unconfirmed = Das Beenden des Pi-Prozesses konnte nicht bestätigt werden. Starte Gupi neu, bevor du die Verbindung wiederherstellst.
action-retry = Erneut versuchen

command-search-placeholder = Aktionen suchen oder Befehl eingeben
command-empty = In dieser Sitzung sind keine Pi-Befehle verfügbar

command-group-app = Anwendung
command-group-extensions = Erweiterungsbefehle
command-group-skills = Skills
command-group-prompts = Vorlagen für Eingabeaufforderungen
command-scope-user = Persönlich
command-scope-project = Projekt
command-scope-temporary = Temporär
command-connection-unavailable = Pi ist nicht bereit
command-dismiss = Schließen
command-complete = Abschließen
command-send-text = Senden
command-execute = Ausführen

command-scope-current = Aktuelle Sitzung

conversation-working-duration = Wird bearbeitet: { $duration }
conversation-tool-group-skill = Gelesene Skills ({ $count })
conversation-shell-line = { $shell } · { $action } { $summary }
conversation-tool-action-skill =
    { $state ->
        [running] Liest Skill
        [complete] Skill gelesen
        [failed] Skill konnte nicht gelesen werden
       *[unfinished] Lesen des Skills nicht abgeschlossen
    }

# Unified settings
settings-page-general = Allgemein
settings-page-pi = Pi
settings-page-keys = Tastenkürzel
settings-page-skills = Skills
settings-page-prompts = Eingabeaufforderungen
settings-page-about = Über
settings-key-reset = Standard wiederherstellen
settings-key-reset-all = Alle Standardwerte wiederherstellen
settings-key-reset-all-confirm = Standardbelegungen für alle Tastenkürzel wiederherstellen? Alle benutzerdefinierten Tastenkürzel werden gelöscht.
settings-key-clear = Tastenkürzel löschen
settings-key-cancel = Änderungen verwerfen
settings-key-unbound = Kein Tastenkürzel zugewiesen
settings-key-recording = Tastenkürzel drücken, Esc bricht ab
settings-key-conflict = Widersprüchliches oder ungültiges Tastenkürzel
settings-key-invalid = Gib ein gültiges Tastenkürzel ein oder lasse das Feld leer, um die Belegung zu entfernen.
settings-resource-refresh = Neu laden
settings-resource-reload-help = Nur persönliche Ressourcen. Lade bestehende Sitzungen manuell neu, damit die Änderungen wirksam werden.
settings-resource-working = Wird bearbeitet …
settings-resource-pi-required = Speichere zuerst unter Pi-Einstellungen ein funktionierendes Pi-Programm und prüfe es.
settings-resource-invalid-name = Verwenden Sie einen gültigen Dateinamen ohne Pfadtrenner.
settings-resource-register = Lokal hinzufügen
settings-resource-create = Erstellen
settings-resource-empty = Keine passenden Ressourcen.
settings-resource-delete = In den Papierkorb verschieben
settings-resource-save = Text speichern
shortcut-save-task = Speichern
settings-resource-loading = Text wird gelesen …
settings-resource-confirm-remove = Nur die ausgewählte Datei wird in den Papierkorb verschoben; ihr Ordner bleibt erhalten.
settings-package-install = Paket installieren
settings-package-update = Aktualisieren
settings-package-remove = Entfernen
settings-package-source-help = Paketquelle: npm:name, eine Git-URL oder ein absoluter lokaler Pfad.
settings-package-extensions = Erweiterungen { $count }
settings-package-skills = Skills { $count }
settings-package-prompts = Vorlagen { $count }
settings-package-themes = Designs { $count }
settings-skill-search = Skills nach Name, Beschreibung, Pfad oder Quelle suchen
settings-skill-collapse = Einklappen
settings-resource-edit = Bearbeiten…
settings-about-gupi = Version
settings-about-pi = Version
settings-about-path = Aufgelöster Pfad
settings-about-status = Prüfstatus
settings-about-unavailable = Noch nicht verfügbar
settings-editor-discard = Nicht gespeicherte Textänderungen verwerfen?
settings-package-confirm-remove = Entfernt das Paket aus dem gewählten Pi-Bereich. Lokale Quellordner bleiben erhalten.
settings-extension-heading = Eigenständige Erweiterungen
settings-template-heading = Befehlvorlagen
settings-system-heading = Systemanweisungen
settings-config-heading = Konfigurationsdatei
settings-config-open = Konfigurationsdatei öffnen
settings-mode-help = Dem System folgen, um automatisch zwischen hellen und dunklen Designs zu wechseln.
settings-light-help = Wird im hellen Modus verwendet.
settings-dark-help = Wird im dunklen Modus verwendet.
settings-pi-unsaved = Pfad nicht gespeichert. Beim Prüfen wird die aktuelle Eingabe validiert, ohne sie zu speichern.
settings-pi-saved = Der aktuelle Pfad ist gespeichert. Prüfe erneut, ob Pi verfügbar ist.
settings-resource-location = Speicherort anzeigen
settings-package-source = Paketquelle
settings-package-empty = Keine persönlichen Pi-Pakete installiert.
settings-package-resources-empty = Keine deklarierten Ressourcen in diesem Paket gefunden.
settings-resource-name = Name
settings-resource-none = Es sind noch keine persönlichen Ressourcen dieses Typs vorhanden.
settings-resource-view = Anzeigen
settings-resource-readonly-badge = Schreibgeschützt
settings-source-personal = Persönlich
settings-source-external = Extern
settings-system-replace = Standard-Systemanweisung ersetzen
settings-system-replace-help = Ersetzt Pi’s Standard-Systemanweisung vollständig.
settings-system-append = Persönliche Anweisungen anhängen
settings-system-append-help = Behält die Standard-Systemanweisung bei und hängt diese Anweisungen an.
settings-resource-success = Vorgang für „{ $target }“ abgeschlossen. Lade bestehende Sitzungen manuell neu.
settings-resource-failed = Vorgang für „{ $target }“ fehlgeschlagen.
settings-about-help = Zeigt die letzte Prüfung des gespeicherten Pfads. Öffne die Pi-Einstellungen, um erneut zu prüfen.
settings-key-reveal-session = Sitzungsdatei anzeigen

settings-key-group-app = Anwendung
settings-key-group-conversation = Gespräch
settings-key-group-files = Sitzungsdateien

settings-package-kind-extensions = Erweiterungen
settings-package-kind-skills = Skills
settings-package-kind-themes = Designs
settings-package-kind-prompts = Vorlagen

settings-template-search = Vorlagennamen, Beschreibungen oder Quellen suchen
settings-template-collapse = Vorschau einklappen

temporary-title = Temporäre Gespräche
attachment-add = Dateien anhängen
attachment-remove = Anhang entfernen
attachment-file = Datei
attachment-clipboard = Bild aus Zwischenablage
image-preview-close = Vorschau schließen
image-preview-open = Bildvorschau öffnen
image-preview-zoom-in = Bild vergrößern
image-preview-zoom-out = Bild verkleinern
shortcut-global = Globale Tastenkürzel
shortcut-launcher = Temporäres Fenster
shortcut-add = Vorlagenaufgabe hinzufügen…
shortcut-edit = Vorlagenaufgabe bearbeiten…
shortcut-delete = Vorlagenaufgabe löschen
shortcut-name = Name
shortcut-template = Befehlvorlage
shortcut-source = Eingabequelle
shortcut-selection = Ausgewählter Text
shortcut-clipboard = Zwischenablage
shortcut-fallback = Ausgewählter Text, andernfalls Zwischenablage
shortcut-model = Modell
shortcut-thinking = Denkstufe
shortcut-default-model = Pi-Standardmodell
shortcut-default-thinking = Pi-Standard-Denkstufe
shortcut-personal = Persönlich
shortcut-template-required = Wähle eine Befehlvorlage aus.
shortcut-reload-options = Optionen neu laden
temporary-prewarm = Temporäre Gespräche vorwärmen
temporary-prewarm-help = Ein Pi-Prozess bleibt im Hintergrund bereit, damit neue temporäre Gespräche schneller starten. In Messungen benötigt er je nach Erweiterungen etwa 60 MB Arbeitsspeicher. Erweiterungen werden vorab initialisiert, der Anmeldestatus aktualisiert und Netzwerkanfragen ausgeführt.
temporary-clean-released = Freigegebene Arbeitsbereiche
temporary-clean = Bereinigen
temporary-clean-help = Freigegebene temporäre Arbeitsbereiche in den Papierkorb verschieben. Aktive Gespräche bleiben erhalten.
temporary-cleaned = Arbeitsbereiche in den Papierkorb verschoben
shortcut-tasks = Vorlagenaufgaben

shortcut-select-template = Eingabeaufforderungsvorlage auswählen

temporary-search-placeholder = Temporäre Gespräche durchsuchen
temporary-search-empty = Keine passenden temporären Gespräche
temporary-toggle-input = Eingabe wechseln
temporary-hide = Ausblenden
session-search-open = Gespräch öffnen

temporary-actions = Aktionen
temporary-paste-answer = Letzte Antwort einfügen
temporary-reveal-workspace = Arbeitsordner anzeigen
temporary-search-actions = Aktionen suchen …
temporary-switch-session = Temporäres Gespräch wechseln
temporary-paste-failed = Antwort kopiert. Automatisches Einfügen fehlgeschlagen. Prüfe die Bedienungshilfen-Berechtigung und die Zielanwendung oder füge den Text manuell ein.
temporary-session-1 = Zu temporärem Gespräch 1 wechseln
temporary-session-2 = Zu temporärem Gespräch 2 wechseln
temporary-session-3 = Zu temporärem Gespräch 3 wechseln
temporary-session-4 = Zu temporärem Gespräch 4 wechseln
temporary-session-5 = Zu temporärem Gespräch 5 wechseln
temporary-session-6 = Zu temporärem Gespräch 6 wechseln
temporary-session-7 = Zu temporärem Gespräch 7 wechseln
temporary-session-8 = Zu temporärem Gespräch 8 wechseln
temporary-session-9 = Zum letzten temporären Gespräch wechseln
temporary-send = Senden
temporary-trash = Temporäres Gespräch in den Papierkorb verschieben
settings-key-stop-or-hide = Generierung stoppen / temporäres Fenster ausblenden

conversation-queue-title = Warteschlange ({ $count })
conversation-queue-steer = Aktuellen Durchlauf lenken
conversation-queue-follow-up = Folgeaufgabe
conversation-queue-restore = Gesamten Warteschlangentext in den Entwurf zurückholen
conversation-queue-clear = Alle Nachrichten aus der Warteschlange löschen
conversation-queue-no-text = Nachricht ohne Text
conversation-queue-unavailable = Warteschlangeninhalt ist noch nicht verfügbar
conversation-queue-text-only = Beim Zurückholen der Warteschlange wird nur Text wiederhergestellt; eingereihte Bilder können nicht wiederhergestellt werden.

conversation-retry-countdown = Neuer Versuch { $attempt }/{ $total } in etwa { $seconds } s
conversation-retry-waiting = Neuer Versuch { $attempt }/{ $total }: wartet auf Pi
conversation-summary-retry-countdown = Erneuter Versuch für Zusammenfassung { $attempt }/{ $total } in etwa { $seconds } s
conversation-summary-retry-waiting = Erneuter Versuch für Zusammenfassung { $attempt }/{ $total }: wartet auf Pi

message-details-open = Details anzeigen …
message-details-copy-all = Alles kopieren
tool-detail-command = Befehl
tool-detail-content = Inhalt
tool-detail-changes = Änderungen

settings-notifications = Benachrichtigungen
settings-notification-help = Systembenachrichtigungen verwenden eine allgemeine Beschreibung. Öffne eine Benachrichtigung, um zum Gespräch zurückzukehren. Ungelesene Zähler werden zurückgesetzt, wenn das Gespräch im Vordergrund geöffnet ist.
settings-notification-waiting = Im Hintergrund benachrichtigen, wenn eine Eingabe benötigt wird
settings-notification-failures = Im Hintergrund benachrichtigen, wenn eine Aufgabe fehlschlägt
settings-notification-plugins = Plugin-Erinnerungen als Systembenachrichtigungen im Hintergrund senden
settings-notification-attention = Aufmerksamkeit anfordern, wenn im Hintergrund eine Eingabe benötigt wird
settings-notification-completion = Benachrichtigungen bei abgeschlossener Antwort
notification-off = Aus
notification-background = Nur im Hintergrund
notification-always = Immer
notification-waiting = Wartet auf deine Eingabe
notification-completed = Deine Antwort ist fertig
notification-failed = Nach einem Fehler ist eine Aufgabe nicht abgeschlossen
notification-plugin = Plugin-Erinnerungen
notification-unread = Ungelesene Gespräche
notification-running = Wird ausgeführt
notification-clear = Erinnerungen löschen
notification-session-notices = Gesprächserinnerungen

settings-icon-theme = Anwendungssymbol
settings-icon-theme-help = Ändert das Logo in der App und das Dock-Symbol der laufenden macOS-App. Finder und die Windows-Taskleiste behalten das mitgelieferte Symbol.
icon-theme-classic = Klassisch
icon-theme-classic-gradient = Klassisch mit Farbverlauf
icon-theme-color = Pi-Farben
icon-theme-color-gradient = Pi-Farbverlauf
icon-theme-pride = Regenbogen
icon-theme-ukraine = Ukraine
icon-theme-ukraine-gradient = Ukraine mit Farbverlauf

language-traditional-chinese = 繁體中文
language-japanese = 日本語
language-korean = 한국어
language-german = Deutsch
language-french = Français
language-spanish = Español
language-portuguese-brazil = Português (Brasil)
menu-about = Über Gupi
menu-conversation = Gespräch
menu-edit = Bearbeiten
menu-view = Darstellung
menu-window = Fenster
menu-help = Hilfe
menu-services = Dienste
menu-hide = Gupi ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-undo = Widerrufen
menu-redo = Wiederholen
menu-cut = Ausschneiden
menu-copy = Kopieren
menu-paste = Einsetzen
menu-select-all = Alles auswählen
menu-minimize = Minimieren
menu-zoom = Zoomen
menu-fullscreen = Vollbild umschalten
menu-docs = Gupi-Benutzerhandbuch
menu-pi-docs = Pi-Dokumentation
menu-report-issue = Problem melden
menu-logs = Protokolle anzeigen
menu-copy-diagnostics = Diagnose kopieren
settings-permissions = Systemberechtigungen
settings-accessibility-help = Ausgewählter Text und das Einfügen in andere Anwendungen erfordern möglicherweise Bedienungshilfen-Zugriff. Aktiviere Gupi in den Systemeinstellungen und versuche die Aktion erneut. Falls das Einfügen fehlschlägt, kannst du die Antwort weiterhin kopieren.
settings-accessibility-open = Bedienungshilfen-Einstellungen
settings-notification-permission-help = Wenn Hinweise oder das Dock-Badge fehlen, erlaube Gupi Mitteilungen und Badges in den Systemeinstellungen. Die Berechtigung wird angefordert, wenn du die Funktion zum ersten Mal verwendest.
settings-notification-permission-open = Mitteilungseinstellungen
settings-native-language-help = Die App-Sprache ändert sich sofort. Starte Gupi neu, damit sie für macOS-Systemdialoge übernommen wird. Windows-Systemdialoge richten sich nach der Windows-Anzeigesprache.
settings-diagnostics-help = Enthält App-Version, Plattform, Pi-Befehl sowie Speicherorte der Konfigurations- und Protokolldateien. Enthält keine Gespräche, Anmeldedaten oder Umgebungsvariablen.

setup-preferences-title = Sprache und Erscheinungsbild
setup-preferences-step = Sprache und Erscheinungsbild
setup-desktop-title = Tastenkürzel und Benachrichtigungen
setup-desktop-step = Tastenkürzel und Benachrichtigungen
setup-desktop-help = Du kannst diese Optionen später in den Einstellungen ändern.
setup-page-skip = Diese Seite überspringen
setup-skip-all = Standardeinstellungen verwenden
setup-pi-later = Pi später einrichten
action-open = Öffnen

setup-appearance-options = Design und Symbol auswählen
setup-pi-install-guide = Pi installieren
setup-pi-model-guide = Ein Modell verbinden

conversation-plugin-message = Plugin-Nachricht
conversation-session-info-command = Sitzungsinformationen…
conversation-session-info-title = Sitzungsinformationen
conversation-session-info-identity = Identität und Speicherort
conversation-session-info-name = Unterhaltung
conversation-session-info-id = Pi-Sitzungs-ID
conversation-session-info-directory = Arbeitsverzeichnis
conversation-session-info-file = Sitzungsdatei
conversation-session-info-not-saved = Noch nicht gespeichert
conversation-session-info-runtime = Laufzeitkonfiguration
conversation-session-info-model = Modell
conversation-session-info-thinking = Denkstufe
conversation-session-info-usage = Nutzung
conversation-session-info-input = Eingabe-Tokens
conversation-session-info-output = Ausgabe-Tokens
conversation-session-info-cache-read = Cache-Lesezugriffe
conversation-session-info-cache-write = Cache-Schreibzugriffe
conversation-session-info-cost = Von Pi gemeldete Kosten
conversation-session-info-context = Aktueller Kontext (Tokens / Fenster / Auslastung)
conversation-session-info-context-value = { $tokens } von { $window } Tokens ({ $percent })
conversation-session-info-counts = Sitzungsstatistik
conversation-session-info-user-messages = Nutzernachrichten
conversation-session-info-assistant-messages = Assistant-Nachrichten
conversation-session-info-tool-calls = Tool-Aufrufe
conversation-session-info-tool-results = Tool-Ergebnisse
conversation-session-info-total-messages = Nachrichten insgesamt

conversation-find = In Unterhaltung suchen
conversation-find-placeholder = In Unterhaltung suchen
conversation-find-count = { $current } von { $total }
conversation-find-previous = Vorheriger Treffer (Umschalt+Enter)
conversation-find-next = Nächster Treffer (Enter)
composer-find = Im Entwurf suchen
composer-match-case = Groß-/Kleinschreibung beachten
composer-replace = Ersetzen
composer-replace-all = Alle ersetzen
conversation-find-close = Suche schließen (Esc)

# Composer resources
command-select-resource = In Nachricht einfügen
command-group-files = Dateien und Ordner
resource-files-loading = Projektdateien und -ordner werden gesucht…
resource-open-file = Datei öffnen
resource-skill-content = Skill-Anweisungen
resource-template-unreadable = Die Prompt-Vorlage konnte nicht gelesen werden. Laden Sie die Ressourcen neu und versuchen Sie es erneut.
resource-template-unused-files = Diese Vorlage verwendet nicht alle Argumente der referenzierten Dateien. Ergänze die fehlenden Parameter (z. B. $ARGUMENTS) oder entferne diese Verweise vor dem Senden.
resource-search-files = Projektdateien und -ordner suchen…
resource-choose-files = Dateien oder Ordner auswählen…

resource-edit-in-composer = Hier eine Ressource wählen; Argumente im Nachrichteneingabefeld bearbeiten.
resource-template-unclosed-quote = Schließe die Anführungszeichen in den Vorlagenargumenten, bevor du Dateiverweise sendest.

resource-answer-required = Wählen Sie vor dem Absenden eine Antwort.

menu-check-updates = Nach Updates suchen…
updates-title = Updates
updates-check = Nach Updates suchen
updates-automatic = Automatisch nach Updates suchen
updates-automatic-help = Sucht stündlich auf GitHub nach neuen Versionen. Downloads starten nur auf Ihren Wunsch.
updates-idle = Prüfen, ob eine neue Version von Gupi verfügbar ist.
updates-checking = Suche nach Updates
updates-current = Sie verwenden die aktuelle Version
updates-unpublished = Es wurde noch keine stabile Version veröffentlicht.
updates-available = Gupi { $version } ist verfügbar
updates-release = Versionshinweise und Downloads
updates-install-help = Verwenden Sie zum Aktualisieren das ursprüngliche Installationsprogramm oder Ihren Paketmanager.
updates-error-network = Updates konnten nicht geprüft werden. Prüfen Sie die Verbindung und versuchen Sie es erneut.
updates-error-rate-limit = Das GitHub-Anfragelimit wurde erreicht. Versuchen Sie es später erneut.
updates-error-response = Die Versionsinformationen konnten nicht gelesen werden. Versuchen Sie es später erneut.

updates-install = Herunterladen und installieren…
updates-native-progress = Schließen Sie das Update im Update-Fenster ab.
updates-install-failed = Das Update konnte nicht abgeschlossen werden. Versuchen Sie es erneut oder öffnen Sie Gupi neu und prüfen Sie die Protokolle.
updates-installing = Aktualisierung auf Gupi { $version } läuft
updates-install-failed-title = Gupi { $version } konnte nicht installiert werden
updates-install-failed-help = Sie können diese Version weiter verwenden. Versuchen Sie es erneut oder prüfen Sie die Ursache in den Protokollen.
updates-restart-help = Die Installation speichert Entwürfe, schließt Pi-Verbindungen und startet Gupi neu.
updates-show-progress = Update-Fortschritt anzeigen…

shortcut-screenshot = Bildschirmaufnahme
screenshot-failed = Der Bildschirm konnte nicht aufgenommen werden. Versuche es erneut.
screenshot-permission-required = Für Screenshots ist die Erlaubnis zur Bildschirmaufnahme erforderlich. Erlaube Gupi unter Systemeinstellungen → Datenschutz & Sicherheit → Bildschirmaufnahme und versuche es erneut. Starte Gupi zuerst neu, falls macOS dazu auffordert.

# Project files and source preview
files-title = Dateien
files-panel = Arbeitsbereich
files-close = Panel schließen
files-refresh = Ordner aktualisieren
files-preview = Vorschau
files-readonly = Schreibgeschützt
files-wrap = Zeilenumbruch
files-reload = Datei neu laden
files-loading = Wird gelesen…
files-expanded = Aufgeklappt
files-collapsed = Zugeklappt
files-incomplete = Einige Einträge konnten nicht gelesen werden. Erneut versuchen
files-read-failed = Datei oder Ordner konnte nicht gelesen werden. Erneut versuchen
files-unsupported = Diese Datei kann nicht angezeigt werden
files-too-large = Vorschaulimit überschritten (1 MiB oder 20.000 Zeilen)
files-long-line = Lange Zeilen: Syntaxhervorhebung deaktiviert
files-no-session = Wählen Sie eine Unterhaltung, um Projektdateien anzuzeigen

files-actions = Dateiaktionen
files-directory-actions = Ordneraktionen
files-show-tree = Dateibaum anzeigen
files-hide-tree = Dateibaum ausblenden
files-copy-path = Pfad kopieren
files-reveal = Im Dateibaum anzeigen
files-close-source = Datei schließen
files-focus-source = Quelltext fokussieren
files-conversation = Unterhaltung
files-conversation-busy = Unterhaltung, Antwort läuft
files-view = Ansicht
files-source = Quelltext

files-link-label = { $name } — symbolischer Link
files-link-directory-label = { $name } — verknüpfter Ordner, { $state }
files-link-unavailable-label = { $name } — Link-Ziel nicht verfügbar
files-link-unavailable = Link-Ziel nicht verfügbar

# Settings and shortcuts redesign
settings-page-packages = Pakete
settings-app-language = App-Sprache
settings-config-location = Speicherort
settings-temporary-storage = Speicher für temporäre Gespräche
settings-accessibility = Bedienungshilfen
settings-open-system-settings = Systemeinstellungen öffnen
settings-color-mode-label = Modus
settings-light-help-active = Wird im hellen Modus verwendet. Derzeit aktiv.
settings-dark-help-active = Wird im dunklen Modus verwendet. Derzeit aktiv.
settings-icon-theme-help-other = Ändert das Logo in der App. Taskleiste und Dateimanager behalten das mitgelieferte Symbol.
settings-notification-background-heading = Hintergrundaktivität
settings-notification-completion-heading = Antwort abgeschlossen
settings-notification-permission-help-windows = Wenn Hinweise fehlen, erlaube Gupi-Mitteilungen in den Windows-Einstellungen. Die Berechtigung wird bei der ersten Nutzung angefragt.
settings-pi-status-ready = Verfügbar · { $version } · { $path }
settings-pi-draft = Nicht gespeichert
settings-pi-saved-tag = Gespeichert
settings-diagnostics = Diagnose
settings-open-pi = Pi-Einstellungen öffnen
settings-resource-actions = Weitere Aktionen
settings-resource-delete-ellipsis = In den Papierkorb verschieben …
settings-resource-from-package = Aus { $package }
settings-resource-open-package = Paket anzeigen
settings-key-customized = Angepasst
settings-key-customized-only = Nur angepasste
settings-key-group-system = Globale Tastenkürzel
settings-key-system-help = Diese Tastenkürzel funktionieren, solange Gupi läuft – auch wenn eine andere App aktiv ist.
settings-key-group-workspace = Arbeitsbereich und Dateien
settings-key-reset-all-ellipsis = Alle Standardwerte wiederherstellen …
settings-key-confirm = Bestätigen
settings-key-unsaved = Nicht gespeichert
settings-key-scope-any-window = Jedes Gupi-Fenster
settings-key-scope-palette = Haupt-, temporäres und Startfenster
settings-key-scope-conversation = Gespräche im Haupt- und temporären Fenster
settings-key-scope-messages = Wenn die Nachrichtenliste fokussiert ist
settings-key-scope-stop = Hauptfenster: Generierung stoppen · Temporäres Fenster: ausblenden
settings-key-scope-temporary = Temporäres Fenster
settings-key-scope-temporary-paste = Temporäres Fenster; reines Enter wirkt nicht in Textfeldern
settings-key-search = Tastenkürzel suchen
settings-key-search-keystroke = Nach Tasten suchen
settings-key-search-clear = Tastensuche löschen
settings-key-sessions = Zu temporärem Gespräch 1–9 wechseln
settings-key-sessions-expand = Alle zeigen
settings-key-sessions-collapse = Einklappen
settings-key-show-conflict = Anzeigen
settings-key-used-by = Bereits von „{ $command }“ verwendet ({ $scope })
settings-key-task-actions = Aufgabenaktionen
settings-key-task-description = /{ $template } · { $source }
settings-key-task-enabled = Aufgabe aktivieren
shortcut-delete-ellipsis = Vorlagenaufgabe löschen …

# Package catalog
packages-installed-tab = Installiert
packages-browse-tab = Durchsuchen
packages-search = Pakete suchen
packages-source-npm = Ergebnisse stammen aus npm-Paketen mit dem Schlagwort „pi-package“.
packages-directory = Pi-Paketverzeichnis
packages-loading = Wird geladen …
packages-retry = Erneut versuchen
packages-installed = Installiert
packages-previous = Zurück
packages-next = Weiter
packages-back = Zurück
packages-latest = Zuletzt veröffentlicht: { $version }
packages-publisher = Veröffentlicht von { $publisher }
packages-repository = Repository
packages-npm = npm-Seite
packages-install-source = Installationsquelle
packages-declared = Deklarierte Inhalte
packages-undeclared = Das Paket deklariert seine Inhalte nicht; sie werden nach der Installation aufgeführt.
packages-installed-version = Installiert: { $version }
packages-files-missing = Dateien fehlen
packages-trust = Pakete führen Code mit deinen Berechtigungen aus.
packages-done = Fertig. Lade bestehende Sitzungen neu oder starte eine neue, um die Änderung zu laden.
packages-failed = Pi hat einen Fehler gemeldet:
packages-install = Installieren
packages-copy-source = Installationsquelle kopieren
packages-open-repository = Repository öffnen
packages-open-npm = npm-Seite öffnen
packages-problem-network = Die npm-Registry ist nicht erreichbar. Prüfe die Verbindung und versuche es erneut.
packages-problem-rate-limited = Die npm-Registry begrenzt Anfragen. Versuche es später erneut.
packages-problem-not-found = Paket nicht gefunden.
packages-problem-invalid = Die npm-Registry hat eine unerwartete Antwort geliefert.
settings-package-install-source = Aus Quelle installieren …
settings-package-remove-ellipsis = Entfernen …

# Package browser layout
packages-source-short = npm · pi-package
packages-page = Seite { $page }
packages-page-empty = Keine passenden Pakete auf dieser Seite.
packages-close = Details schließen
packages-local-unavailable = Lokale Paketinformationen sind nicht verfügbar. Aktualisieren Sie die Ressourcen, um Paketaktionen zu aktivieren.
packages-refresh-details = Neu laden

## Pi settings
settings-domain-label = Einstellungsbereich
settings-domain-gupi = Gupi
settings-domain-pi = Pi
settings-page-connection = Verbindung
settings-page-pi-conversation = Unterhaltung
settings-page-pi-network = Netzwerk
pi-group-model = Standardmodell
pi-group-context = Kontext
pi-group-queue = Nachrichtenwarteschlange
pi-group-images = Bilder
pi-group-proxy = Proxy
pi-group-retry = Wiederholung
pi-field-model = Standardmodell
pi-field-model-help = Standard für neue Unterhaltungen; der Modellbereich kann ein anderes Startmodell bestimmen.
pi-field-model-auto = Automatisch
pi-field-model-unavailable = Dieses Modell ist derzeit nicht verfügbar.
pi-field-thinking = Standard-Denkstufe
pi-thinking-unsupported = { $level } (von diesem Modell nicht unterstützt)
pi-field-compaction = Automatisch komprimieren
pi-field-reserve = Reservierte Antwort-Tokens
pi-field-reserve-help = Tokens, die beim Komprimieren für die Antwort des Modells frei bleiben.
pi-field-keep = Beibehaltene aktuelle Tokens
pi-field-keep-help = Aktueller Kontext, den die Komprimierung nicht zusammenfasst.
pi-field-steering = Steuernachrichten
pi-field-follow-up = Folgenachrichten
pi-delivery-one = Einzeln
pi-delivery-all = Alle auf einmal
pi-field-auto-resize = Große Bilder verkleinern
pi-field-auto-resize-help = Verkleinert Bilder vor dem Senden auf höchstens 2000×2000.
pi-field-block-images = Keine Bilder an das Modell senden
pi-field-proxy = HTTP-Proxy
pi-field-proxy-help = Gilt für Anfragen von Pi, nicht von Gupi.
pi-edit-in-global = Global bearbeiten
pi-value-unset = Nicht festgelegt
pi-field-retry = Automatisch wiederholen
pi-field-max-retries = Maximale Wiederholungen
pi-field-base-delay = Anfangsverzögerung (ms)
pi-field-max-delay = Maximale Verzögerung (ms)
pi-source-default = Standard
pi-source-global = Global
pi-source-project = Projekt
pi-unsaved = Nicht gespeichert
pi-changed-on-disk = Seit dem Lesen in der Datei geändert.
pi-invalid-count = Gib eine ganze Zahl ab 0 ein.
pi-menu-inherit = Globalen Wert verwenden
pi-menu-default = Standard wiederherstellen
pi-field-actions = Feldaktionen
pi-scope-global = Global
pi-scope-label = Geltungsbereich
pi-trust-untrusted = Nicht vertrauenswürdig
pi-trust-untrusted-help = Pi verwendet die Einstellungen dieses Projekts erst, wenn dem Projekt vertraut wird.
pi-trust-action = Projekt vertrauen…
pi-trust-title = „{ $name }“ vertrauen?
pi-trust-body = Pi lädt die Projekteinstellungen und Ressourcen dieses Ordners, installiert seine Projektpakete und führt seine Projekterweiterungen aus. Übergeordneten Ordnern wird nicht vertraut.
pi-trust-confirm = Projekt vertrauen
pi-settings-save = Speichern
pi-settings-discard = Verwerfen
pi-settings-file-actions = Weitere Aktionen
pi-settings-open-file = settings.json öffnen
pi-settings-reload = Neu laden
pi-settings-invalid = Korrigiere vor dem Speichern die markierten Felder.
pi-settings-conflict = Einige Einstellungen wurden nach dem Lesen in der Datei geändert. Lade neu und speichere dann erneut.
pi-settings-locked = Die Einstellungsdatei wird von einem anderen Prozess verwendet. Versuche es erneut.
pi-settings-unsaved-title = Pi-Einstellungen speichern?
pi-settings-unsaved-body = Deine Änderungen an den Pi-Einstellungen wurden nicht gespeichert.
pi-settings-loading = Wird geladen…
pi-settings-unsupported = Zum Bearbeiten der Pi-Einstellungen hier ist Pi 1.1.0 oder neuer erforderlich. Installiert: { $version }.
pi-settings-unavailable = Pi ist nicht verfügbar. Prüfe die Seite „Verbindung“.
pi-models-loading = Modelle werden geladen…
pi-models-retry = Erneut versuchen
pi-project-settings = Pi-Projekteinstellungen…

pi-scope-choose-folder = Projektordner wählen…
pi-scope-choose-folder-action = Wählen
settings-resource-group-project = Dieses Projekt
settings-resource-group-inherited = Global übernommen
settings-source-project = Dieses Projekt
settings-resource-same-global = Gleicher Name wie global · Projekt zuerst
settings-resource-same-project = Gleicher Name wie im Projekt · Projekt zuerst
settings-resource-not-loaded = Nicht geladen (Projekt nicht vertrauenswürdig)
settings-resource-edit-global = Global bearbeiten
settings-resource-none-project = Im .pi-Ordner dieses Projekts gibt es noch keine.
settings-system-project-file = Projektdatei
settings-system-uses-global = Nutzt global
settings-system-use-global = Global verwenden
settings-system-use-global-title = { $file } wieder global verwenden?
settings-system-use-global-body = Die Projektdatei wird in den Papierkorb verschoben und Pi greift auf die globale Datei zurück.
settings-editor-changed = Die Datei wurde nach dem Öffnen geändert und daher nicht gespeichert. Neu laden verwirft diese Änderungen; sonst abbrechen.
settings-editor-reload = Neu laden
settings-editor-unsaved-title = Änderungen an { $file } speichern?
settings-editor-unsaved-body = Deine Textänderungen sind noch nicht gespeichert.

pi-project-settings-folder = Pi-Projekteinstellungen — { $folder }

packages-install-project = Im Projekt { $folder } installieren
packages-project-delta = Globale Paketfilter · schreibgeschützt
packages-project-filtered = In diesem Projekt gefiltert
packages-project-replaced = Durch Projekt ersetzt
packages-project-replaces = Ersetzt globales Paket

settings-resource-disabled = Deaktiviert
settings-theme-heading = Eigenständige Themes
settings-project-package-empty = Keine Pakete in diesem Projekt.

pi-model-scope = Modellbereich
pi-model-scope-help = Neue Unterhaltungen verwenden das Standardmodell, wenn es zum Bereich passt, sonst das erste passende Modell. Die Modellauswahl innerhalb einer Unterhaltung bleibt uneingeschränkt.
pi-model-scope-add-model = Modell hinzufügen…
pi-model-scope-add-pattern = Muster hinzufügen
pi-model-scope-up = Nach oben
pi-model-scope-down = Nach unten
pi-model-scope-delete = Muster entfernen
pi-model-scope-unrestricted = Unbeschränkt
pi-model-scope-unrestricted-project = Unbeschränkt (überschreibt global)
pi-model-scope-blank = Muster dürfen nicht leer sein.
pi-model-scope-malformed = Dieser Wert muss eine Liste von Zeichenfolgen sein. Korrigiere ihn in der Einstellungsdatei.

conversation-edited-files = { $count ->
    [one] { $count } Datei bearbeitet
   *[other] { $count } Dateien bearbeitet
    }
conversation-edit-write = Schreiben
conversation-edit-error = Fehler
conversation-written-content = Geschriebener Inhalt
conversation-edit-operation = Vorgang { $index }
conversation-edit-more-files = { $count ->
    [one] { $count } weitere Datei anzeigen
   *[other] { $count } weitere Dateien anzeigen
    }
conversation-edit-less-files = Weniger Dateien anzeigen
conversation-edit-more-operations = { $count ->
    [one] { $count } weiteren Vorgang anzeigen
   *[other] { $count } weitere Vorgänge anzeigen
    }
conversation-edit-previous-operations = Vorherige Vorgänge
conversation-edit-stats-tooltip = Netto hinzugefügte und entfernte Zeilen aus zusammengeführten aufgezeichneten Patches. Schreibvorgänge und nicht zusammenführbare Dateien sind ausgeschlossen; dies ist kein vollständiger Arbeitsbereichsvergleich.
conversation-edit-file-label = { $path } — { $state }
conversation-edit-operation-stats-tooltip = Hinzugefügte und entfernte Zeilen in diesem aufgezeichneten Patch.
conversation-edit-uncombined = Zusammenführen nicht möglich; einzelne Vorgänge werden angezeigt

# Advanced Pi settings
settings-page-pi-tools = Werkzeuge & Umgebung
pi-group-tools = Werkzeuge
pi-group-shell = Shell
pi-group-package-command = Paketverwaltung
pi-group-privacy-trust = Datenschutz & Vertrauen
pi-group-advanced = Erweitert
pi-group-provider = Anbieter-Wiederholungen
pi-field-default-tools = Standardwerkzeuge
pi-field-codemode-mode = Codemode-Modus
pi-field-codemode-budget = Deklarationsbudget
pi-field-shell-path = Shell-Pfad
pi-field-shell-prefix = Befehlspräfix
pi-field-npm-command = npm-Befehl
pi-field-telemetry = Installationstelemetrie
pi-field-project-trust = Standard-Projektvertrauen
pi-field-model-thinking = Denkstufen je Modell
pi-field-model-overrides = Komprimierung je Modell
pi-field-budget-minimal = Minimal
pi-field-budget-low = Niedrig
pi-field-budget-medium = Mittel
pi-field-budget-high = Hoch
pi-field-cache-warming = Cache-Vorwärmung
pi-field-transport = Transport
pi-field-http-timeout = HTTP-Leerlaufzeit (ms)
pi-field-websocket-timeout = WebSocket-Verbindungszeit (ms)
pi-field-provider-timeout = Anfragezeitlimit (ms)
pi-field-provider-retries = Wiederholungen
pi-field-provider-delay = Maximale Wartezeit (ms)
pi-timeout-disabled = Aus
pi-tools-startup-help = Erweiterungen und MCP können weitere Werkzeuge aktivieren. Dies ist keine Sicherheitsgrenze oder Live-Liste.
pi-map-add-model = Modell hinzufügen
pi-map-remove-local = Lokale Überschreibung entfernen
pi-model-thinking-help = Beim Start haben explizite Stufen und Sitzungen Vorrang; Modellwechsel verwenden diesen Wert. Ein Denk-Suffix im Modellbereich hat Vorrang.
pi-model-overrides-help = Tokenwerte erben unabhängig. Nur geänderte Felder werden gespeichert.
pi-trust-always-title = Projekten standardmäßig vertrauen?
pi-trust-always-body = Pi vertraut Projekten ohne passende Entscheidung, lädt deren Einstellungen und führt Erweiterungen aus. Explizite Entscheidungen und Vertrauenserweiterungen haben weiterhin Vorrang.
pi-telemetry-env-on = PI_TELEMETRY überschreibt diese Einstellung: aktiviert
pi-telemetry-env-off = PI_TELEMETRY überschreibt diese Einstellung: deaktiviert
pi-codemode-help = Codemode-Einstellungen erfordern die aktivierte integrierte codemode-Erweiterung und das aktive codemode-Werkzeug.
pi-thinking-budget-help = Gilt nur für Anbieter und Modelle mit Tokenbudget-Unterstützung.
pi-cache-warming-help = Vorwärmanfragen verursachen Verbrauch.
pi-telemetry-help = Steuert Installationstelemetrie, nicht Updateprüfungen oder sämtliche Analysen.
pi-provider-retry-help = Pi empfiehlt hier 0.
pi-trust-always-confirm = Standardmäßig vertrauen
pi-choice-ask = Nachfragen
pi-choice-always = Immer vertrauen
pi-choice-never = Nie vertrauen
pi-choice-codemode-on = Direkte Werkzeuge und Codemode
pi-choice-codemode-only = Nur Codemode
pi-choice-streaming = Beim Streaming
pi-choice-idle = Auch im Leerlauf
pi-choice-auto = Automatisch

pi-thinking-budgets = Denkbudgets (Token)
pi-model-unavailable-short = Nicht verfügbar
pi-models-unavailable = Modellliste konnte nicht geladen werden
pi-map-model = Modell
pi-map-reserve = Reservierte Token
pi-map-keep = Letzte Token behalten
pi-map-token-action = { $field }: { $action }
pi-tools-add = Hinzufügen
pi-tools-custom = Benutzerdefiniert…
pi-tool-remove = { $tool } entfernen
pi-tools-preview = Beim Start: { $tools }
pi-npm-invalid = Befehl mit geschlossenen Anführungszeichen und nicht leerem ersten Argument eingeben.
pi-timeout-off = Deaktiviert
pi-npm-help = Shell-Anführungszeichen erhalten Leerzeichen und leere Argumente.
pi-budget-input = Denkbudget { $level } (Token)

pi-group-resource-paths = Ressourcenpfade
pi-field-resource-extensions = Erweiterungen
pi-field-resource-skills = Skills
pi-field-resource-prompts = Prompts
pi-field-resource-themes = Themes
pi-resource-paths-help = Unveränderte Einträge in der Datei dieses Bereichs, in ihrer Reihenfolge.
pi-resource-unsupported = Nicht unterstütztes Format · schreibgeschützt
pi-resource-absent = Schlüssel fehlt
pi-resource-empty = Leeres Array []
pi-resource-up = Nach oben
pi-resource-down = Nach unten
pi-resource-remove = Eintrag entfernen
pi-resource-add = Hinzufügen
pi-resource-clear = Array leeren []
pi-resource-remove-key = Schlüssel entfernen
pi-resource-entry-actions = Eintragsaktionen

# Pi configuration files
pi-files-models = Modelle und Anbieter
pi-files-mcp = MCP
pi-files-startup-only = Pi liest diese Datei beim Start einer neuen Sitzung. Bestehende Sitzungen werden nicht neu geladen.
pi-files-global-only = Diese Datei gilt nur global. Zum Bearbeiten den globalen Bereich wählen.
pi-files-comments = Beim Speichern werden Kommentare aus der Datei entfernt.
pi-files-add = Hinzufügen…
pi-files-edit = Bearbeiten…
pi-files-delete = Löschen
pi-files-override = Überschreibung
pi-files-definition = Vollständige Definition
pi-files-disabled = Deaktiviert
pi-files-duplicate = Dieser Name steht im Konflikt mit einem vorhandenen Eintrag.
pi-files-invalid = Eintrag konnte nicht gelesen oder gespeichert werden. Felder und Konfigurationsdatei prüfen.
pi-files-secret-set = Gesetzt · beibehalten
pi-files-secret-keep = Beibehalten
pi-files-secret-replace = Durch neuen Wert ersetzen
pi-files-secret-remove = Entfernen
pi-files-name = Name
pi-files-key = Schlüssel
pi-files-model = Modell
pi-files-add-model = Modell hinzufügen
pi-files-on = Ein
pi-files-off = Aus

# Structured configuration editor
pi-files-label-name = Anzeigename
pi-files-label-id = Modell-ID
pi-files-label-baseUrl = Basis-URL
pi-files-label-api = API
pi-files-label-apiKey = API-Schlüssel
pi-files-label-authHeader = Authentifizierungsheader
pi-files-label-oauth = OAuth
pi-files-label-compat = Kompatibilität
pi-files-label-models = Modelle
pi-files-label-modelOverrides = Modellüberschreibungen
pi-files-label-enabled = Aktiviert
pi-files-label-exposure = Bereitstellung
pi-files-label-type = Transport
pi-files-label-description = Beschreibung
pi-files-label-command = Befehl
pi-files-label-url = URL
pi-files-label-cwd = Arbeitsverzeichnis
pi-files-label-timeout = Zeitlimit
pi-files-label-toolExposure = Tool-Bereitstellung
pi-files-label-args = Argumente
pi-files-label-env = Umgebungsvariablen
pi-files-label-headers = Header
pi-files-label-clientId = Client-ID
pi-files-label-clientSecret = Client-Geheimnis
pi-files-label-callbackPort = Callback-Port
pi-files-label-callbackUrl = Callback-URL
pi-files-label-scope = Berechtigungen
pi-files-label-clientName = Client-Name
pi-files-label-clientRegistration = Client-Registrierung
pi-files-label-authServerMetadataUrl = URL der Authentifizierungsmetadaten
pi-files-label-provider = Anbieter
pi-files-label-reasoning = Schlussfolgern
pi-files-label-contextWindow = Kontextfenster
pi-files-label-maxTokens = Maximale Ausgabetokens
pi-files-label-input = Eingabetypen
pi-files-label-cost = Kosten
pi-files-label-thinkingLevelMap = Zuordnung der Denkstufen
pi-files-label-inputLimits = Eingabegrenzen
pi-files-label-promptCache = Prompt-Cache
pi-files-label-samplingParams = Sampling-Parameter
pi-files-label-samplingParamsByThinkingLevel = Sampling nach Denkstufe
pi-files-label-autoEnableCodemode = Codemode automatisch aktivieren
pi-files-providers = Anbieter
pi-files-servers = MCP-Server
pi-files-automation = Codemode
pi-files-empty = Keine Einträge
pi-files-basic = Grundlagen
pi-files-connection = Verbindung
pi-files-exposure-section = Bereitstellung
pi-files-authentication = Authentifizierung
pi-files-advanced = Erweitert
pi-files-back = Zurück
pi-files-stage = Änderungen vormerken
pi-files-secret-present = Gesetzt
pi-files-add-value = Neuer Wert
pi-files-confirm-add = Hinzufügen
pi-files-definition-kind = Definition
pi-files-provider-summary =
    { $models ->
        [one] { $models } Modell
       *[other] { $models } Modelle
    } · { $overrides ->
        [one] { $overrides } Überschreibung
       *[other] { $overrides } Überschreibungen
    }

# Pi provider authentication
pi-auth-title = Authentifizierung
pi-auth-help = Zugangsdaten liegen in Pis auth.json. Änderungen gelten vollständig in neuen Sitzungen. Gupi verbindet bestehende Sitzungen nicht neu und synchronisiert deren Modelllisten nicht.
pi-auth-add = API-Schlüssel hinzufügen…
pi-auth-replace = API-Schlüssel ersetzen…
pi-auth-api-key = API-Schlüssel
pi-auth-oauth = OAuth
pi-auth-unknown = Unbekannt
pi-auth-missing = Keine gespeicherten Zugangsdaten
pi-auth-set = Bereits gesetzt
pi-auth-empty = Keine Anbieter gespeichert. Fügen Sie einen API-Schlüssel hinzu.
pi-auth-provider = Anbieter-ID
pi-auth-key-placeholder = Neuen API-Schlüssel eingeben
pi-auth-saving = Wird gespeichert …
pi-auth-candidates = Anbieter auswählen
pi-auth-check = Konfiguration prüfen
pi-auth-checking = Konfiguration wird geprüft
pi-auth-ready = Pi hat eine verwendbare Zugangskonfiguration gefunden. Das Token wurde nicht validiert.
pi-auth-not-ready = Pi hat keine verwendbare Zugangskonfiguration gefunden.
pi-auth-invalid = Pi meldet eine ungültige Konfiguration.
pi-auth-check-failed = Konfiguration konnte nicht geprüft werden.
pi-auth-provider-not-found = Anbieter nicht gefunden.
pi-auth-not-configured = Keine Zugangsdaten konfiguriert.
pi-auth-not-available = Zugangsdaten nicht verfügbar.
pi-auth-invalid-state = Pi konnte den Authentifizierungsstatus nicht lesen.
pi-auth-copy-login = Anmeldebefehl kopieren
pi-auth-login-help = Anmeldebefehl kopiert. Führen Sie ihn im Pi-Terminal aus, um sich erneut anzumelden.
pi-auth-oauth-help = Nur lokaler Eintrag. Pi versucht die Zugangsdaten bei Verwendung möglicherweise zu erneuern. Melden Sie sich bei Bedarf erneut an.
pi-auth-expired = Gespeicherter Ablaufzeitpunkt überschritten
pi-auth-expires = Gespeicherter Ablauf: { $time }
pi-auth-remove = Zugangsdaten entfernen…
pi-auth-logout = Abmelden…
pi-auth-remove-title = Zugangsdaten für „{ $provider }“ entfernen?
pi-auth-logout-title = Von „{ $provider }“ abmelden?
pi-auth-remove-help = Nur lokale Zugangsdaten werden gelöscht. Server-Tokens werden nicht widerrufen. Umgebungsvariablen oder apiKey in models.json können weiterhin authentifizieren.
pi-auth-remove-env = Umgebungs- und Konfigurationswerte des Anbieters werden ebenfalls entfernt.
pi-auth-remove-confirm = Entfernen
pi-auth-logout-confirm = Abmelden
pi-auth-replace-title = Zugangsdaten für „{ $provider }“ ersetzen?
pi-auth-replace-help = Der gesamte Eintrag einschließlich Tokens und unbekannter Felder wird durch einen API-Schlüssel ersetzt.
pi-auth-replace-confirm = Ersetzen
pi-auth-read-error = auth.json konnte nicht gelesen werden.
pi-auth-parse-error = auth.json muss ein gültiges JSON-Objekt enthalten. Bearbeitung ist deaktiviert.
pi-auth-busy = auth.json ist gesperrt. Versuchen Sie es erneut.
pi-auth-conflict = Dieser Anbieter wurde auf dem Datenträger geändert. Laden Sie die Datei neu.
pi-auth-write-error = auth.json konnte nicht geschrieben werden. Laden Sie den aktuellen Stand neu.
pi-auth-input-error = Wählen Sie einen Anbieter oder geben Sie eine nicht leere, einzeilige ID und einen API-Schlüssel ein.
pi-auth-login-select-help = Anmeldebefehl kopiert. Führen Sie /login im Pi-Terminal aus und wählen Sie den Anbieter.

# Authentication and model provider settings
pi-files-auth-stored = Zugangsdaten unter Authentifizierung gespeichert
pi-files-manage-auth = Unter Authentifizierung verwalten
pi-files-api-key-auth-help = Bei gespeicherten Zugangsdaten unter Authentifizierung greift Pi nicht auf diesen apiKey zurück. Gespeicherte Zugangsdaten bedeuten nicht, dass die Authentifizierung gültig ist.
pi-auth-models-help = Gespeicherte Zugangsdaten beeinflussen die Verwendung von apiKey in models.json. Pi authentifiziert nach den Regeln des Anbieters.
pi-auth-edit-models = Unter Modelle und Anbieter bearbeiten

pi-provider-empty-id = ⟨Leere ID⟩
pi-auth-check-unavailable = Pi kann diese Anbieter-ID nicht prüfen.

settings-skill-name-help = Ordnername. Pi empfiehlt Kleinbuchstaben, Ziffern und einzelne Bindestriche, höchstens 64 Zeichen.

settings-skill-name-warning = Dieser Name entspricht nicht den Pi-Empfehlungen; er kann trotzdem erstellt werden. Der name in SKILL.md wird hier nicht geprüft.

settings-prompt-name-help = Aufruf über /Name. Leerraum ist nicht erlaubt.

settings-prompt-invalid-name = Verwenden Sie einen gültigen Dateinamen ohne Leerraum oder Pfadtrenner.

shortcut-add-title = Vorlagenaufgabe hinzufügen

shortcut-edit-title = Vorlagenaufgabe bearbeiten

shortcut-options-failed = Vorlagen- oder Modelloptionen konnten nicht geladen werden. Prüfen Sie die Pi-Verbindung und versuchen Sie es erneut.

pi-auth-row-action = { $provider }: { $action }

pi-auth-add-title = API-Schlüssel hinzufügen

pi-auth-replace-editor-title = API-Schlüssel ersetzen

temporary-clean-title = Freigegebene Arbeitsverzeichnisse bereinigen?

settings-package-remove-title = „{ $name }“ entfernen?

settings-resource-delete-title = „{ $name }“ in den Papierkorb verschieben?

shortcut-delete-title = Vorlagenaufgabe „{ $name }“ löschen?

settings-key-control-label = { $command }: { $binding }
settings-key-control-recording = { $command }: { $binding } — { $state }

# MCP CLI login and last-check results
pi-mcp-help = Prüfung und Anmeldung gelten für Pis integriertes MCP. Erweiterungen können andere Sitzungszustände haben. Dienste mit auth.provider können hier eine Anmeldung benötigen und in Sitzungen dennoch funktionieren.
pi-mcp-reconnect = Damit eine laufende Sitzung die gespeicherte MCP-Konfiguration vollständig lädt, wählen Sie im Gesprächsmenü „Erneut verbinden“. Neue Sitzungen laden sie automatisch.
pi-mcp-global-cwd = Globale Prüfungen laufen in einem leeren temporären Ordner. Relative Pfade können sich in Sitzungen anders verhalten.
pi-mcp-save-first = Änderungen zuerst speichern oder verwerfen
pi-mcp-check = Verbindung prüfen
pi-mcp-running = Wird ausgeführt…
pi-mcp-last-check = Letzte Prüfung { $time }
pi-mcp-config-error = Konfiguration enthält Fehler
pi-mcp-untrusted = Projekt nicht vertrauenswürdig; Pi nutzt nur die globale Konfiguration
pi-mcp-resources = Ressourcen verfügbar
pi-mcp-connected = { $count ->
    [one] Verbunden ({ $count } Werkzeug)
   *[other] Verbunden ({ $count } Werkzeuge)
    }
pi-mcp-needs-auth = Anmeldung erforderlich
pi-mcp-connection-failed = Verbindung fehlgeschlagen
pi-mcp-disconnected = Nicht verbunden
pi-mcp-not-checked = Nicht geprüft
pi-mcp-unsupported-name = Pi unterstützt die CLI-Anmeldung und -Abmeldung für diesen Namen nicht
pi-mcp-login = Anmelden
pi-mcp-logout = Abmelden
pi-mcp-login-title = Bei MCP-Dienst „{ $name }“ anmelden
pi-mcp-logout-title = Von MCP-Dienst „{ $name }“ abmelden?
pi-mcp-login-help = Falls nötig, öffnet Pi einen Browser. Schließen Sie dort die Anmeldung ab.
pi-mcp-logout-help = Löscht lokal gespeicherte Zugangsdaten, ohne die Serverautorisierung zu widerrufen oder laufende Sitzungen sofort zu trennen. Verbinden Sie diese Sitzungen erneut.
pi-mcp-login-terminal = Falls kein Browser erscheint, abbrechen und pi mcp login -- { $name } im Terminal ausführen.
pi-mcp-completed = Befehl abgeschlossen
pi-mcp-cancelled = Abgebrochen
pi-mcp-timeout = Zeitlimit überschritten; Ergebnisse unvollständig
pi-mcp-login-failed = Anmeldung fehlgeschlagen. Zugangsdaten wurden möglicherweise vor dem Verbindungsfehler gespeichert. Prüfen Sie die Verbindung.
pi-mcp-failed = Vorgang fehlgeschlagen
pi-mcp-close = Schließen
pi-mcp-scope-project = Projekt
pi-mcp-disabled = Deaktiviert
pi-mcp-check-failed = Prüfung fehlgeschlagen
pi-mcp-check-timeout = Zeitlimit der Prüfung überschritten; Ergebnisse unvollständig

workspace-changes = Änderungen
workspace-show-turn-files = Dateien dieser Runde anzeigen
workspace-hide-turn-files = Dateien dieser Runde ausblenden
workspace-latest-changes = Änderungen der letzten Runde
workspace-git-changes = Git-Änderungen
workspace-close-tab = Tab schließen
workspace-close-others = Andere Tabs schließen
workspace-close-right = Tabs rechts schließen
workspace-out-of-scope = Diese Antwort liegt außerhalb des aktuellen Bereichs.
workspace-net-zero = Alle Änderungen dieser Antwort heben sich auf.
workspace-open-file = Im Datei-Tab öffnen
workspace-next-operations = Nächste Vorgänge
workspace-open-change = { $path } im Arbeitsbereich öffnen

history-open = Unterhaltungsverlauf öffnen
history-peek = Verlauf vorübergehend anzeigen
history-close = Unterhaltungsverlauf schließen
workspace-return = Zurück zum Arbeitsbereich
history-panel-title = Verlauf
history-panel-options = Verlaufsoptionen
workspace-view-changes = Änderungen ansehen

workspace-new-tab = Neuer Tab
workspace-all-tabs = Alle Tabs
workspace-tools = Werkzeuge
workspace-recent = Zuletzt geöffnet
workspace-no-changes = In dieser Unterhaltung gibt es noch keine Änderungen.
workspace-recent-unavailable = Diese Änderungen sind im aktuellen Bereich nicht verfügbar.
workspace-just-now = Gerade eben
workspace-minutes-ago = Vor { $count } Min.
workspace-maximize = Arbeitsbereich maximieren
workspace-restore = Arbeitsbereich wiederherstellen

# Direct Shell command output
shell-title = Shell
shell-running = Befehl läuft
shell-stopping = Befehl wird gestoppt
shell-stop = Befehl stoppen
shell-cancelled = Abgebrochen
shell-exit-code = Exit-Code { $code }
shell-completed = Abgeschlossen · Exit-Status unbekannt
shell-excluded = Nicht im Modellkontext enthalten
shell-show-all = Gesamte Ausgabe anzeigen
shell-show-less = Weniger Ausgabe anzeigen
shell-open-full-output = Vollständige Ausgabe öffnen
shell-display-truncated = Nur die neueste Ausgabe wird angezeigt.

titlebar-git-branch = Git-Branch: { $name }
titlebar-git-detached = Losgelöster HEAD: { $name }

# Diff reader
diff-worktree = Git
diff-unstaged = Nicht vorgemerkt
diff-staged = Vorgemerkt
diff-untracked = Unversioniert
diff-filter = Pfade filtern…
diff-previous-file = Vorherige Datei
diff-next-file = Nächste Datei
diff-unified = Vereinheitlicht
diff-split = Nebeneinander
diff-wrap = Zeilenumbruch
diff-actions = Dateiaktionen
diff-word = Wortunterschiede
diff-context = Alle unveränderten Zeilen
diff-expand-file = Diese Datei ausklappen
diff-copy-path = Dateipfad kopieren
diff-copy-patch = Patch kopieren
diff-copy-content = Vollständigen Dateitext kopieren
diff-external = In externem Editor öffnen
diff-refresh = Git-Änderungen aktualisieren
diff-show-git-list = Git-Änderungsliste anzeigen
diff-hide-git-list = Git-Änderungsliste ausblenden
diff-refresh-failed = Aktualisierung fehlgeschlagen. Bisherige Ergebnisse sind möglicherweise veraltet.
diff-loading = Änderungen werden geladen…
diff-not-repository = Dieser Ordner liegt in keinem Git-Arbeitsverzeichnis
diff-empty = Keine Änderungen
diff-no-results = Keine passenden Dateien
diff-retry = Erneut versuchen
diff-recorded-context = Änderungen dieses Laufs · nur aufgezeichneter Kontext
diff-added = Hinzugefügt
diff-deleted = Gelöscht
diff-modified = Geändert
diff-conflict = Konflikt · schreibgeschützt
diff-special = Spezialdatei · schreibgeschützt
diff-binary = Binärdatei
diff-too-large = Diese Datei überschreitet die Textlesegrenzen
diff-git-unavailable = Git ist nicht verfügbar. Installiere Git und aktualisiere die Ansicht.
diff-files = Dateien
diff-conflicts = Konflikte
diff-direction-staged = HEAD → Index
diff-direction-unstaged = Index → Arbeitsbaum
diff-direction-untracked = Leer → Arbeitsbaum
diff-updating = Vorherige Version wird aktualisiert…
diff-collapse-file = Diese Datei einklappen
diff-update-failed = Diese Version wurde nicht aktualisiert
diff-reading-options = Leseoptionen
diff-reading-options-narrow = Leseoptionen: Der Inhaltsbereich ist für die geteilte Ansicht zu schmal; Verbreitern stellt die bevorzugte Ansicht wieder her
diff-view = Ansicht
diff-display = Anzeige
diff-list-view = Liste
diff-tree-view = Baum
diff-stats-incomplete = Unvollständige Statistik

workspace-back-conversation = Zurück zum Gespräch
workspace-back-content = Zurück zum Inhalt
workspace-open = Arbeitsbereich öffnen
workspace-close = Arbeitsbereich schließen

diff-invalid-path = Der Dateiname ist kein gültiges UTF-8 und kann nicht gelesen werden
diff-no-text-changes = Keine Textänderungen

resource-open-failed = Die Datei konnte nicht geöffnet werden. Sie existiert möglicherweise nicht mehr oder es ist keine geeignete Anwendung verfügbar.
link-not-opened = Dieser Linktyp lässt sich hier nicht öffnen.
resource-shown-runnable = Gupi hat { $name } im Ordner angezeigt, da die Datei Programme ausführen kann.

diff-conflict-label = Konflikt
diff-read-failed = Änderungen konnten nicht gelesen werden. Bitte erneut versuchen.

# Conversation navigation
conversation-navigation-jump = Zur Nutzernachricht { $number } springen: { $question }
conversation-navigation-current = Aktueller Abschnitt. Zur Nutzernachricht { $number } springen: { $question }
conversation-navigation-no-text = Kein Textinhalt

error-technical-details = Technische Details
conversation-load-failed = Gesprächsinhalt konnte nicht geladen werden.
conversation-refresh-failed = Gesprächsinhalt konnte nicht aktualisiert werden. Der angezeigte Inhalt ist möglicherweise veraltet.
history-load-failed = Gesprächsverlauf konnte nicht geladen werden.
history-refresh-failed = Gesprächsverlauf konnte nicht aktualisiert werden. Der angezeigte Verlauf ist möglicherweise veraltet.
conversation-runtime-failed = Bei der Ausführung von Pi ist ein Problem aufgetreten.
conversation-storage-failed = Auf lokale Gesprächsdaten konnte nicht zugegriffen werden. Prüfen Sie die Details sowie den Speicherort und die Berechtigungen der Dateien.
conversation-workspace-unsaved = Nicht gesendete Entwürfe können nicht gespeichert werden
conversation-workspace-corrupt = conversations.toml ist beschädigt. Nach der Sicherung speichert Gupi Entwürfe in einer neuen Datei.
conversation-workspace-inaccessible = Gupi konnte conversations.toml nicht lesen oder sichern. Prüfen Sie die Berechtigungen für die Datei und ihren Ordner.
conversation-workspace-recover = Sichern und zurücksetzen
conversation-workspace-backup-title = conversations.toml gesichert
conversation-workspace-backup-message = Die Originaldatei wurde als { $filename } gespeichert.
composer-model-load-failed = Modelle konnten nicht geladen werden.
composer-thinking-load-failed = Denkstufen konnten nicht geladen werden.
composer-model-change-failed = Die Änderung des Modells oder der Denkstufe konnte nicht bestätigt werden.
command-load-failed = Befehle konnten nicht geladen werden.
resource-files-failed = Dateien konnten nicht gesucht werden. Prüfen Sie den Pfad und suchen Sie erneut.

quote-in-composer = Im Eingabefeld zitieren
quote-select-text = Wähle den zu zitierenden Text aus.
quote-select-diff-lines = Wähle Zeilennummern auf einer Seite des Diffs aus.
quote-composer-unavailable = Der normale Nachrichtenentwurf kann gerade nicht bearbeitet werden.
quote-message-title =
    { $role ->
        [user] Benutzer — Inhalt bei Auswahl:
       *[assistant] Assistent — Inhalt bei Auswahl:
    }
quote-file-title = Datei — Inhalt bei Auswahl: { $path }, Zeilen { $start }–{ $end }
quote-turn-title = Änderungen dieses Durchlaufs — Inhalt bei Auswahl: { $path }, { $side ->
        [original] Originalseite
       *[modified] geänderte Seite
    }, Zeilen { $start }–{ $end }
quote-staged-title = Git · Vorgemerkt — Inhalt bei Auswahl: { $path }, { $side ->
        [original] Originalseite
       *[modified] geänderte Seite
    }, Zeilen { $start }–{ $end }
quote-unstaged-title = Git · Nicht vorgemerkt — Inhalt bei Auswahl: { $path }, { $side ->
        [original] Originalseite
       *[modified] geänderte Seite
    }, Zeilen { $start }–{ $end }
quote-untracked-title = Git · Unverfolgt — Inhalt bei Auswahl: { $path }, { $side ->
        [original] Originalseite
       *[modified] geänderte Seite
    }, Zeilen { $start }–{ $end }
quote-disabled-menu =
    { $reason ->
        [selection] Im Eingabefeld zitieren — Text auswählen
        [diff] Im Eingabefeld zitieren — Zeilennummern einer Seite auswählen
       *[composer] Im Eingabefeld zitieren — Nachrichtenentwurf nicht bearbeitbar
    }

quote-action = Zitieren
quote-line-count = { $lines } Zeilen
quote-more-lines = … { $lines } weitere Zeilen
quote-comment-placeholder = Kommentar hinzufügen (optional)…
quote-comment-prefix = { "Kommentar: " }
quote-message-short =
    { $role ->
        [user] Deine Nachricht
       *[assistant] Assistentenantwort
    }
quote-file-short = { $name } · Zeilen { $start }–{ $end }
quote-diff-short = { $name } · { $side ->
        [original] ursprüngliche Seite
       *[modified] geänderte Seite
    } · { $start }–{ $end } Zeilen
quote-command-unavailable = Dieser Befehl unterstützt noch keine Zitate. Formuliere ihn als normale Nachricht oder entferne die Zitate vor dem Senden.
quote-invalid-boundary = Verschiebe das Zitat vor dem Senden aus dem Codeblock, Kommentar oder anderen Markdown-Block.

quote-count =
    { $count ->
        [one] { $count } Zitat
       *[other] { $count } Zitate
    }
quote-selected-text = Ausgewählter Text:
quote-list-source = { $source }:
quote-user-comment = Benutzerkommentar:
quote-edit-comment = Kommentar bearbeiten
quote-delete-number = Zitat { $number } löschen: { $source }
quote-clear = Zitate leeren
quote-edit-label = Kommentar { $number } bearbeiten: { $source }
files-unavailable = Vorschau nicht verfügbar
files-open-external = Mit Standard-App öffnen
image-preview-fit = Einpassen
image-preview-actual-size = Originalgröße

shell-placeholder = Befehl zum Ausführen eingeben
shell-command = Shell-Befehl
shell-include = In Kontext aufnehmen
shell-context-help = ! nimmt die Ausgabe in den Modellkontext auf, !! schließt sie aus. Beim Öffnen von Shell zweimal ! drücken, um sie auszuschließen. Befehle lösen keine Modellantwort aus.
shell-return-help = Zurück zur Nachricht; Esc stoppt zuerst aktive Aufgaben.
shell-return = Zurück zur Nachricht
shell-run = Ausführen
shell-input-running = Befehl läuft; im Gespräch stoppen
shell-history-previous = Vorheriger Befehl
shell-history-next = Nächster Befehl

conversation-input-handled = An Erweiterung übergeben

tool-nested-calls = Verschachtelte Aufrufe
tool-nested-show-all = Alle protokollierten Aufrufe anzeigen
tool-nested-recent = Nur die letzten 8 anzeigen
tool-nested-incomplete = Die Pi-Aufzeichnung ist unvollständig: Aufrufe oder Argumente können fehlen oder Aufrufe noch nicht abgeschlossen sein.
tool-nested-arguments-omitted = Pi hat diese Argumente ausgelassen.
tool-nested-duration = { $milliseconds } ms
tool-trace-duration = Dauer { $milliseconds } Millisekunden

pi-settings-newer-edits = Die Einstellungen wurden gespeichert, es gibt aber neuere Änderungen. Verwerfen Sie die neueren Änderungen der gespeicherten Seite, bevor Sie erneut speichern.
pi-settings-refresh-conflict = Die Datei wurde extern geändert. Ihre lokalen Änderungen bleiben erhalten. Speichern Sie sie oder verwerfen Sie sie.
pi-map-refresh-draft = Die lokale Zuordnung und ungültige Eingaben bleiben erhalten. Korrigieren oder verwerfen Sie die Eingaben und laden Sie dann neu, um andere Schlüssel zusammenzuführen.
pi-settings-refresh-rejected = Die Aktualisierung konnte nicht angewendet werden. Ihre Änderungen bleiben erhalten.

settings-search = Einstellungen suchen
settings-search-empty = Keine passenden Einstellungen
settings-search-empty-description = In { $domain } gibt es keine Einstellungen zu „{ $query }“.
settings-clear-search = Suche löschen

# Owned settings pages
settings-connection-description = Die von Gupi verwendete Pi-Programmdatei prüfen und speichern.
settings-key-table-command = Befehl und Beschreibung
settings-key-table-binding = Tastenkürzel und Aktionen
settings-pi-current = Aktuelle Verbindung
settings-pi-saved-connection = Gespeichertes Pi
pi-list-item-action = { $action }: { $field }, Eintrag { $index }

pi-files-open-file = { $filename } öffnen
settings-key-app-heading = Tastenkürzel in Gupi
settings-key-app-help = In Gupi verwenden; der Geltungsbereich steht bei jedem Befehl.
settings-key-launcher-help = Temporäres Fenster anzeigen, auch wenn Gupi im Hintergrund läuft.
settings-theme-preview = Gupi · Designvorschau

# Conversation tool previews and records
tool-detail-view-record = Vollständige Aufzeichnung anzeigen…
tool-detail-copy-command = Befehl kopieren
tool-detail-copy-output = Ausgabe kopieren
tool-detail-copy-section = Gesamten aufgezeichneten Abschnitt kopieren
tool-preview-first-lines = Zeigt den Anfang ({ $shown } von { $total } Zeilen).
tool-preview-last-lines = Zeigt das Ende ({ $shown } von { $total } Zeilen).
tool-preview-first-fragment = Nur ein Ausschnitt vom Anfang wird angezeigt.
tool-preview-last-fragment = Nur ein Ausschnitt vom Ende wird angezeigt.
tool-preview-images = Aufgezeichnete Bilder: { $count }
tool-preview-patch = Aufgezeichneter Patch
tool-preview-nested = Aufgezeichnete untergeordnete Aufrufe: { $count }
tool-preview-nested-failed = Fehlgeschlagene untergeordnete Aufrufe: { $count }
shell-no-output = Keine Ausgabe
tool-preview-failed-steps = Fehlgeschlagene Schritte: { $count }
