# `Makefile`

ملف يوفر أوامر مختصرة وسهلة لتشغيل سكربتات الأدوات:

```makefile
build:
	@./tools/build.sh

run: build
	@./tools/run.sh

debug: build
	@./tools/debug.sh

clean:
	cargo clean
```

وهذا يتيح للمطورين كتابة:
- `make run`
- `make debug`
