PREFIX ?= /usr
BUILD_DIR ?= build
CARGO ?= cargo
CMAKE ?= cmake

.PHONY: all build test install uninstall deb clean

all: build

build:
	$(CARGO) build --release
	$(CMAKE) -S . -B $(BUILD_DIR) -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=$(PREFIX)
	$(CMAKE) --build $(BUILD_DIR) --parallel

test:
	$(CARGO) test --locked

install: build
	$(CARGO) install --path . --locked
	$(CMAKE) --install $(BUILD_DIR)

uninstall:
	rm -f $(PREFIX)/bin/wallforge
	rm -rf $(PREFIX)/lib/qt6/qml/org/kde/wallforge
	rm -rf $(PREFIX)/share/plasma/wallpapers/org.kde.wallforge
	rm -rf $(PREFIX)/share/wallforge

deb: build
	./packaging/deb/build.sh $(CURDIR)

clean:
	rm -rf $(BUILD_DIR) target packaging/deb/wallforge_*
