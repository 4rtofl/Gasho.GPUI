# SPDX-FileCopyrightText: 2027 4rtofl
#
# SPDX-License-Identifier: MPL-2.0

### サーバーセットアップ.

## The first page, and the one to choose how to set Gasho up on

setup-start = Rozpocznij
setup-method = Sposób konfiguracji
setup-method-note = Konfigurację serwerów możesz uruchomić w każdej chwili.
setup-quick = Szybka konfiguracja
setup-quick-note-mac = Konfiguruje Gasho na tym Macu.
setup-quick-note-pc = Konfiguruje Gasho na tym komputerze.
setup-servers = Konfiguracja serwerów
setup-servers-note = Łączy się z serwerami przez SSH i konfiguruje na nich Gasho.
setup-have-server = Masz już serwer Gasho?
setup-daemon-stopped = Daemon nie działa
setup-daemon-not-ready = Nie udało się przygotować programu Daemon.
setup-back = Wróć do konfiguracji

## The machines

setup-step-machines = Maszyny
setup-step-software = Dodatkowe oprogramowanie
setup-machines-title = Maszyny, na których będą działać agenci
setup-machines-note = Dodaj przez SSH maszyny, na których będą pracować agenci.
setup-machines-none = Nie znaleziono maszyn, z którymi nawiązano już połączenie.
setup-machine-add = Dodaj maszynę
setup-os-unknown = Nieznany system
setup-connecting = Łączenie…
setup-ssh-unreachable = Nie można połączyć się z { $host }. Sprawdź adres i to, czy działa tam serwer SSH.
setup-next = Dalej

## Adding a machine

setup-add-title = Dodaj maszynę
setup-add-name = Nazwa wyświetlana
setup-add-host = Nazwa hosta
setup-add-more = Ustawienia zaawansowane
setup-add-port = Port (opcjonalnie)
setup-add = Dodaj
setup-add-required = Wpisz nazwę wyświetlaną i nazwę hosta.
setup-port-invalid = Wpisz port jako liczbę od 1 do 65535.
setup-add-already = Ta maszyna jest już dodana: { $host }

## Editing how a machine is connected to

setup-edit = Edytuj połączenie
setup-edit-user = Nazwa użytkownika
setup-edit-address = Adres maszyny
setup-edit-port = Port
setup-edit-rejoins = Po zapisaniu połączenie zostanie nawiązane ponownie z nowymi danymi.
setup-edit-required = Wpisz nazwę użytkownika i adres maszyny.
setup-edit-listed = Ta maszyna jest już na liście: { $host }

## Connecting to a machine

setup-connect-title = Połącz się z maszyną
setup-ssh-going = Łączenie przez SSH…
setup-trust = To pierwsze połączenie z tą maszyną. Sprawdź odcisk klucza. Kontynuować łączenie?
setup-trust-yes = Tak
setup-trust-no = Nie
setup-checking = Sprawdzanie…
setup-print-write = Wpisz odcisk klucza
setup-print-label = Odcisk klucza odczytany na maszynie
setup-print-match = Porównaj i połącz
setup-print-required = Wpisz odcisk klucza.
setup-print-differs = Odciski klucza nie są zgodne.
setup-password = Hasło
setup-connect = Połącz
setup-password-required = Wpisz hasło.
setup-password-wrong = Hasło jest nieprawidłowe. Wpisz je ponownie.
setup-refused = Nie udało się połączyć za pomocą klucza SSH, a logowanie hasłem nie jest dozwolone.
setup-refused-mac = Zarejestruj na maszynie klucz publiczny tego Maca i połącz się ponownie.
setup-refused-pc = Zarejestruj na maszynie klucz publiczny tego komputera i połącz się ponownie.

## What is to be installed, before it is

setup-confirm-title = Potwierdź instalację
setup-confirm-daemon = Maszyny, na których zostanie zainstalowany Daemon
setup-confirm-daemon-note = Daemon to stale działająca aplikacja, przez którą Gasho steruje agentami.
setup-confirm-windows = Na maszynach z Windows nie można zainstalować programu Daemon przez SSH.
setup-relay = Serwer pośredniczący
setup-relay-note = Gasho potrzebuje serwera pośredniczącego, z którym łączy się każdy Daemon.
setup-relay-windows = Na maszynie z Windows serwer pośredniczący instaluje się samodzielnie. Otwórz ten plik na wybranej maszynie. Aby inne maszyny mogły się łączyć, zezwól na niej na port TCP 7742 w Zaporze systemu Windows.
setup-relay-windows-off = Serwer pośredniczący nie działa na { $machine }. Otwórz pobrany plik na tej maszynie i spróbuj ponownie.
setup-relay-best = Zalecana
setup-relay-find = Szukaj maszyny
setup-relay-none = Nie znaleziono maszyn.
setup-install = Zainstaluj
setup-terminal-run = Uruchom to polecenie w terminalu na { $machine }.

## The agents, Git and the GitHub CLI

setup-software-title = Zainstaluj dodatkowe oprogramowanie
setup-software-none = Potrzebne jest co najmniej jedno z tych narzędzi: Claude Code, Codex, Antigravity, Qwen Code.
setup-install-all = Zainstaluj na wszystkich
setup-login = Zaloguj się
setup-git-set = Skonfiguruj
setup-choose-machine = Wybierz maszynę dla { $product }
setup-do-install = Zainstaluj na { $machine }
setup-do-login = Zaloguj się na { $machine }
setup-do-git = Skonfiguruj na { $machine }
setup-waiting = Oczekuje
setup-installing = Instalowanie…
setup-failed = Błąd
setup-logged-in = Zalogowano
setup-git-done = Skonfigurowano
setup-optional = Opcjonalnie
setup-left = { $count ->
    [one] Pozostała { $count } maszyna
    [few] Pozostały { $count } maszyny
    [many] Pozostało { $count } maszyn
   *[other] Pozostało { $count } maszyn
}
setup-installing-on = Instalowanie na: { $machines }
setup-core-installing = Instalowanie serwera pośredniczącego i programu Daemon…
setup-not-installed = Nie udało się zainstalować na { $machine }: { $product }
setup-relay-unreachable = Nie można połączyć się z { $host }. Sprawdź adres i to, czy działa serwer pośredniczący.
setup-relay-shut-out = Serwer pośredniczący na { $host } nie przyjmuje połączeń z Tailscale. Dodaj GASHO_ALLOW_NETS=lan,tailscale do ~/.config/gasho/hub.env na tej maszynie i uruchom ponownie gasho-hub.
setup-relay-another = { $server } nie jest wybranym serwerem pośredniczącym. Sprawdź adres.
setup-daemon-left = Nie udało się wyrejestrować programu Daemon na { $machine }. Zatrzymaj tam Daemon w terminalu.
setup-open = Otwórz Gasho
setup-quick-title-mac = Gasho na tym Macu
setup-quick-title-pc = Gasho na tym komputerze
setup-quick-installing-mac = Instalowanie na tym Macu…
setup-quick-installing-pc = Instalowanie na tym komputerze…
setup-quick-agent = Zainstaluj agenta
setup-quick-failed = { $count ->
    [one] Nie udało się zainstalować { $count } elementu
    [few] Nie udało się zainstalować { $count } elementów
    [many] Nie udało się zainstalować { $count } elementów
   *[other] Nie udało się zainstalować { $count } elementu
}

## The terms agreed to before a product is installed

setup-terms-title = Zainstaluj { $product }
setup-terms-note = Instalując, akceptujesz te warunki.
setup-terms-on = Instalacja na: { $machines }
setup-terms-use = Warunki korzystania
setup-terms-commercial = Warunki komercyjne
setup-terms-consumer = Warunki dla konsumentów
setup-terms-open = Otwórz: { $terms } ({ $maker })
setup-agree = Zaakceptuj i zainstaluj

## Logging in, and Git

setup-login-title = Zaloguj się do { $product } na { $machine }
setup-quick-login = Zaloguj się do { $product }
setup-login-next = Następne logowanie na: { $machines }
setup-git-title = Skonfiguruj Git
setup-git-note = Ta nazwa i adres e-mail są zapisywane w commitach.
setup-git-on = Maszyny: { $machines }
setup-git-name = Nazwa
setup-git-email = Adres e-mail
setup-git-required = Wpisz nazwę i adres e-mail.
setup-git-email-invalid = Sprawdź format adresu e-mail.

## The server the person has already

setup-hub-title = Połącz się z serwerem pośredniczącym
setup-hub-address = Adres serwera pośredniczącego
setup-hub-required = Wpisz adres serwera pośredniczącego.
setup-hub-invalid = Sprawdź format adresu.
