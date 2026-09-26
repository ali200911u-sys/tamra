.PHONY: build run debug clean

build:
	@./tools/build.sh

run: build
	@./tools/run.sh

debug: build
	@./tools/debug.sh

clean:
	cargo clean
	@echo "✅ تنظيف مكتمل"
