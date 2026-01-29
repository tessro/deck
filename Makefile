PREFIX ?= $(HOME)/.local
PLIST = com.tessro.deck.plist
LAUNCH_AGENTS = $(HOME)/Library/LaunchAgents
UID := $(shell id -u)

.PHONY: build install uninstall restart load unload

build:
	cargo build --release

install: build
	install -d $(PREFIX)/bin
	install -m 755 target/release/deck $(PREFIX)/bin/deck
	install -d $(LAUNCH_AGENTS)
	sed -e 's|__PREFIX__|$(PREFIX)|g' -e 's|__HOME__|$(HOME)|g' $(PLIST) > $(LAUNCH_AGENTS)/$(PLIST)
	chmod 644 $(LAUNCH_AGENTS)/$(PLIST)
	launchctl bootstrap gui/$(UID) $(LAUNCH_AGENTS)/$(PLIST) || true
	launchctl enable gui/$(UID)/com.tessro.deck
	launchctl kickstart gui/$(UID)/com.tessro.deck

uninstall: unload
	rm -f $(PREFIX)/bin/deck
	rm -f $(LAUNCH_AGENTS)/$(PLIST)

restart:
	launchctl kickstart -k gui/$(UID)/com.tessro.deck

load:
	launchctl bootstrap gui/$(UID) $(LAUNCH_AGENTS)/$(PLIST) || true
	launchctl enable gui/$(UID)/com.tessro.deck
	launchctl kickstart gui/$(UID)/com.tessro.deck

unload:
	-launchctl bootout gui/$(UID)/com.tessro.deck
