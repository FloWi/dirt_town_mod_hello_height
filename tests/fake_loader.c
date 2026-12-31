// Loads the built plugin the way the loader does, with a stand-in for the game. Usage: fake_loader PLUGIN SCENARIO
//
// Mac: one program. Windows: this file is built twice, because the plugin looks for the loader in a version.dll next
// to the program. With -DFAKE_VERSION_DLL it becomes that DLL, without it the small program that starts it.
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#ifdef _WIN32
#include <windows.h>
#define EXPORT __declspec(dllexport)
#else
#include <dlfcn.h>
#include <sys/mman.h>
#define EXPORT __attribute__((visibility("default")))
#endif

#if defined(_WIN32) && !defined(FAKE_VERSION_DLL)
int main(int argc, char** argv) {
    char path[1024];
    DWORD n = GetModuleFileNameA(NULL, path, sizeof path);
    char* slash = n && n < sizeof path ? strrchr(path, '\\') : NULL;
    if (!slash || (size_t)(slash - path) + sizeof "\\version.dll" > sizeof path) return 2;
    strcpy(slash, "\\version.dll");
    HMODULE loader = LoadLibraryA(path);
    int (*run)(int, char**) = loader ? (int (*)(int, char**))(void*)GetProcAddress(loader, "run") : NULL;
    if (!run) { printf("FAIL: cannot load %s\n", path); return 1; }
    return run(argc, argv);
}
#else

// Field order as in MLApi, sdk/modloader.h (veilednet/DirtTownModLoader), up to version 3.
typedef struct {
    int version; const char* loader_version; uint8_t* game;
    void (*Log)(const char*, const char*, ...);
    int (*Subscribe)(const char*, int, void*);
    int (*KeyHeld)(const char*, const char*);
    int (*KeyPressed)(const char*, const char*);
    int (*KeyName)(const char*, const char*, char*, int);
    int (*Setting)(const char*, const char*, char*, int);
    int (*SetSetting)(const char*, const char*, const char*);
    void (*Card)(const void*);
    void (*Toast)(const char*);
    void (*FreeMouse)(const char*, int);
    int (*ImGui)(void*);
    float (*NoticeBottom)(void);
    uintptr_t (*Controlled)(uintptr_t);
    int (*PlayerPos)(uintptr_t, double*);
    int (*MachineName)(uintptr_t, char*, int);
    int (*HookCall)(const char*, uint32_t, uint32_t, void*, void**);
    const char *game_id, *game_version, *steam_branch;
    int engine;
} Api;

static Api api;
static void (*tick)(uintptr_t);
static int key, has_pos = 1;
static double pos[3] = {100.5, 42.25, -200.5};
static char toast[256];

static void Log(const char* mod, const char* fmt, ...) {
    va_list a; va_start(a, fmt);
    printf("  log %s: ", mod); vprintf(fmt, a); puts(""); va_end(a);
}
static int Subscribe(const char* mod, int ev, void* fn) {
    if (strcmp(mod, "hello_height") || ev != 1) return 0;
    tick = (void (*)(uintptr_t))fn; return 1;
}
static int KeyPressed(const char* m, const char* n) { int k = key && !strcmp(m, "hello_height") && !strcmp(n, "say hello"); key = 0; return k; }
static void Toast(const char* t) { snprintf(toast, sizeof toast, "%s", t); }
static int PlayerPos(uintptr_t site, double* out) { if (!site || !has_pos) return 0; memcpy(out, pos, sizeof pos); return 1; }
EXPORT const Api* ModLoaderApi(int v) { return v >= 1 && v <= api.version ? &api : 0; }

// The first bytes of the real function, then "return x + z", so both arguments are checked.
#ifdef _WIN32
static uint8_t code[] = {0xc5, 0xe0, 0x57, 0xdb, 0x44, 0x8b, 0x81, 0x20, 0x2c, 0x00, 0x00,
                         0xc5, 0xf2, 0x58, 0xc2, 0xc3};   // vaddss xmm0, xmm1, xmm2; ret
enum { GROUND_OFFSET = 0xD19D00, GAME_SIZE = 0xE00000 };
#else
static uint8_t code[] = {0x08, 0x14, 0x40, 0x91, 0x09, 0x10, 0x6a, 0xb9, 0x23, 0x01, 0x22, 0x1e, 0x02, 0xa4, 0x77, 0xbd,
                         0x00, 0x28, 0x21, 0x1e, 0xc0, 0x03, 0x5f, 0xd6};   // fadd s0, s0, s1; ret
enum { GROUND_OFFSET = 0x8BC700, GAME_SIZE = 0x900000 };
#endif

static uint8_t* make_game(void) {
#ifdef _WIN32
    uint8_t* game = VirtualAlloc(NULL, GAME_SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    if (!game) return NULL;
    memcpy(game + GROUND_OFFSET, code, sizeof code);
    DWORD old;
    if (!VirtualProtect(game, GAME_SIZE, PAGE_EXECUTE_READ, &old)) return NULL;
    FlushInstructionCache(GetCurrentProcess(), game + GROUND_OFFSET, sizeof code);
#else
    uint8_t* game = mmap(0, GAME_SIZE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (game == MAP_FAILED) return NULL;
    memcpy(game + GROUND_OFFSET, code, sizeof code);
    if (mprotect(game, GAME_SIZE, PROT_READ | PROT_EXEC)) return NULL;
    __builtin___clear_cache((char*)game + GROUND_OFFSET, (char*)game + GROUND_OFFSET + sizeof code);
#endif
    return game;
}

// Loads the plugin and lets it start. Returns what went wrong, or NULL.
static const char* load(const char* file) {
#ifdef _WIN32
    static char text[64];
    char path[1024];
    DWORD n = GetFullPathNameA(file, sizeof path, path, NULL);
    if (!n || n >= sizeof path) return "bad path";
    if (!LoadLibraryA(path)) {   // DllMain subscribes
        snprintf(text, sizeof text, "LoadLibrary error %lu", GetLastError());
        return text;
    }
#else
    void* h = dlopen(file, RTLD_NOW | RTLD_LOCAL | RTLD_FIRST);
    if (!h) return dlerror();
    int (*init)(void) = (int (*)(void))dlsym(h, "MLModInit");
    if (!init) return "no MLModInit";
    if (!init()) return "MLModInit refused";
#endif
    return tick ? NULL : "did not subscribe to tick";
}

#ifdef _WIN32
EXPORT int run(int argc, char** argv) {
#else
int main(int argc, char** argv) {
#endif
    if (argc != 3) return 2;
    const char* s = argv[2];
    if (!strcmp(s, "wrong-bytes")) code[4] ^= 1;
    uint8_t* game = make_game();
    if (!game) { puts("FAIL: cannot set up the stand-in game"); return 2; }

    api = (Api){.version = 5, .loader_version = "test", .game = game, .Log = Log, .Subscribe = Subscribe,
                .KeyPressed = KeyPressed, .Toast = Toast, .PlayerPos = PlayerPos, .game_id = "8bc760ee0dcf"};
    const char* want = "hello world! I'm currently at a height of 42.2m at 200.5,100.5";
    static uint8_t site_memory[0x8000];
    uintptr_t site = (uintptr_t)site_memory;
    int press = 1;
    if (!strcmp(s, "seated") || !strcmp(s, "wrong-bytes")) {}
    else if (!strcmp(s, "on-foot-no-height")) { pos[1] = 0; want = "hello world! I'm currently at a height of -100.0m at 200.5,100.5"; }
    else if (!strcmp(s, "unknown-build")) { api.game_id = "000000000000"; pos[1] = 0; want = "hello world! I'm currently at a height of 0.0m at 200.5,100.5"; }
    else if (!strcmp(s, "no-position")) { has_pos = 0; want = "hello world! I don't know where I am yet"; }
    else if (!strcmp(s, "no-site")) { site = 0; want = ""; }
    else if (!strcmp(s, "no-key")) { press = 0; want = ""; }
    else return 2;

    const char* problem = load(argv[1]);
    if (problem) { printf("FAIL %s: %s\n", s, problem); return 1; }
    key = press;
    tick(site);
    int ok = !strcmp(toast, want);
    printf("%s %s: \"%s\"\n", ok ? "ok  " : "FAIL", s, toast);
    return !ok;
}
#endif
