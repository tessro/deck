APP_NAME = Deck.app
APP_DIR = $(HOME)/Applications/$(APP_NAME)
PLIST = com.tessro.deck.plist
LAUNCH_AGENTS = $(HOME)/Library/LaunchAgents
UID := $(shell id -u)

.PHONY: build install uninstall restart load unload

build:
	cargo build --release

install: build
	mkdir -p $(APP_DIR)/Contents/MacOS
	cp Deck.app/Contents/Info.plist $(APP_DIR)/Contents/
	install -m 755 target/release/deck $(APP_DIR)/Contents/MacOS/deck
	codesign -s - -f $(APP_DIR)
	install -d $(LAUNCH_AGENTS)
	sed -e 's|__APP__|$(APP_DIR)|g' -e 's|__HOME__|$(HOME)|g' $(PLIST) > $(LAUNCH_AGENTS)/$(PLIST)
	chmod 644 $(LAUNCH_AGENTS)/$(PLIST)
	launchctl bootstrap gui/$(UID) $(LAUNCH_AGENTS)/$(PLIST) || true
	launchctl enable gui/$(UID)/com.tessro.deck
	launchctl kickstart gui/$(UID)/com.tessro.deck

uninstall: unload
	rm -rf $(APP_DIR)
	rm -f $(LAUNCH_AGENTS)/$(PLIST)

restart:
	launchctl kickstart -k gui/$(UID)/com.tessro.deck

load:
	launchctl bootstrap gui/$(UID) $(LAUNCH_AGENTS)/$(PLIST) || true
	launchctl enable gui/$(UID)/com.tessro.deck
	launchctl kickstart gui/$(UID)/com.tessro.deck

unload:
	-launchctl bootout gui/$(UID)/com.tessro.deck
