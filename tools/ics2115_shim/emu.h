// Shim minimal pour compiler ics2115.cpp de MAME 0.287 (BSD-3) hors de MAME. Oracle uniquement (tools/ics2115_golden.cpp).
#pragma once
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>
#include <utility>
#include <algorithm>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64;
typedef int8_t s8; typedef int16_t s16; typedef int32_t s32; typedef int64_t s64;
typedef u32 offs_t;
#define ATTR_COLD
#define BIT(x, n) (((x) >> (n)) & 1)
#define ACCESSING_BITS_0_7 ((mem_mask & 0x00ffU) != 0)
#define ACCESSING_BITS_8_15 ((mem_mask & 0xff00U) != 0)
#define COMBINE_DATA(varptr) (*(varptr) = (*(varptr) & ~mem_mask) | (data & mem_mask))
enum { CLEAR_LINE = 0, ASSERT_LINE = 1 };
enum endianness_t { ENDIANNESS_LITTLE = 0, ENDIANNESS_BIG = 1 };
#define DEVICE_SELF ""
#define NAME(x) x
#define STRUCT_MEMBER(s, m) s
#define FUNC(x) 0
#define TIMER_CALLBACK_MEMBER(name) void name(s32 param)
#define DECLARE_DEVICE_TYPE(Type, Class) extern int Type;
#define DEFINE_DEVICE_TYPE(Type, Class, Short, Full) int Type = 0;
inline unsigned count_leading_zeros_32(u32 v) { if (!v) return 32; unsigned n = 0; while (!(v & 0x80000000u)) { v <<= 1; n++; } return n; }
class machine_config {};
struct attotime {
  u64 ticks = 0; bool is_never = false;
  static attotime from_ticks(u64 t, u32) { attotime a; a.ticks = t; return a; }
  double as_double() const { return ticks / 33868800.0; }
  static const attotime never; static const attotime zero;
};
inline const attotime attotime::never = [] { attotime a; a.is_never = true; return a; }();
inline const attotime attotime::zero = attotime();
// Minuterie : l'oracle lit `period` (horloges de la puce, 0 = arrêtée) et déclenche lui-même timer_cb.
struct emu_timer { u64 period = 0; void adjust(attotime first, int = 0, attotime = attotime::never) { period = first.is_never ? 0 : first.ticks; } };
struct running_machine_shim { bool side_effects_disabled() const { return false; } std::string describe_context() const { return ""; } };
class device_t {
public:
  struct feature { enum type : u32 { NONE = 0, SOUND = 1 }; };
  using feature_type = feature::type;
  device_t(const machine_config &, int, const char *, device_t *, u32 clock) : m_clock(clock) {}
  virtual ~device_t() {}
  u32 clock() const { return m_clock; }
  running_machine_shim machine() const { return running_machine_shim(); }
  template <typename... T> void save_item(T &&...) {}
  template <typename F, typename O> emu_timer *timer_alloc(F, O) { timers.push_back(new emu_timer()); return timers.back(); }
  std::vector<emu_timer *> timers;
protected:
  virtual void device_start() {}
  virtual void device_reset() {}
  virtual void device_clock_changed() {}
  u32 m_clock;
};
// Flux : l'oracle génère un échantillon à la fois ; update() ne fait rien (les écritures tombent entre deux échantillons).
struct sound_stream {
  int n = 0; s32 acc[2][1] = {{0}, {0}}; u32 rate = 0;
  int samples() const { return n; }
  void add_int(int ch, int i, s32 v, s32) { acc[ch][i] += v; }
  void update() {}
  void set_sample_rate(u32 r) { rate = r; }
};
class device_sound_interface {
public:
  device_sound_interface(const machine_config &, device_t &) {}
  virtual ~device_sound_interface() {}
  sound_stream *stream_alloc(int, int, u32 rate) { m_shim_stream.rate = rate; return &m_shim_stream; }
  sound_stream m_shim_stream;
  template <typename... T> device_sound_interface &add_route(T &&...) { return *this; }
protected:
  virtual void sound_stream_update(sound_stream &) = 0;
};
struct address_space_config { address_space_config(const char *, endianness_t, int, int) {} };
extern std::vector<u8> g_ics_rom;
template <int A, int B, int C, endianness_t E> struct memory_access {
  struct cache { u8 read_byte(u32 a) { a &= 0xffffff; return a < g_ics_rom.size() ? g_ics_rom[a] : 0; } };
};
struct address_space_shim { void install_rom(u32, u32, void *) {} template <typename T> void cache(T &) {} };
class device_memory_interface {
public:
  using space_config_vector = std::vector<std::pair<int, const address_space_config *>>;
  device_memory_interface(const machine_config &, device_t &) {}
  virtual ~device_memory_interface() {}
  bool has_configured_map(int) const { return false; }
  address_space_shim &space(int) { return m_space; }
  address_space_shim m_space;
protected:
  virtual space_config_vector memory_space_config() const = 0;
};
template <typename T> struct required_region_ptr {
  required_region_ptr(device_t &, const char *) {}
  explicit operator bool() const { return !g_ics_rom.empty(); }
  size_t bytes() const { return g_ics_rom.size(); }
  T *target() const { return g_ics_rom.data(); }
};
extern int g_irq_line;
struct devcb_write_line { devcb_write_line(device_t &) {} int bind() { return 0; } void operator()(int s) { g_irq_line = s; } };
