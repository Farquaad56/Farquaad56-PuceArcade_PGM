// Oracle ICS2115 : ics2115.cpp de MAME 0.287 (BSD-3, ref/mame-sound/ics2115.cpp) compilé TEL QUEL avec tools/ics2115_shim/.
// Génère tests-data/ics2115/<scénario>_o.bin : N échantillons × 2 voies i32 LE [gauche, droite] = somme des add_int de toutes les voix
//   (MAME : valeur flottante = somme / 32768 ; le PGM route les deux voies sur un haut-parleur mono : mono = (G + D) / 32768) ;
// et <scénario>_s.bin : N octets, octet k = read(0) après l'échantillon k+1 ; puis <scénario>_i.bin : N octets = ligne IRQ (0/1) après l'échantillon.
// Convention (identique à l'adaptateur Rust, carte T307) : horloge puce 33 868 800 Hz ; diviseur d = clock / rate (1024 en mode 32 voix,
// 768 en mode 24 voix) ; l'échantillon n (n >= 1) est produit à t = n × d. Avant lui : (1) opérations planifiées « avant n » (t = (n-1) × d),
// (2) minuteries dont l'échéance <= n × d, dans l'ordre chronologique (timer_cb(i) puis échéance += période),
// (3) génération d'un échantillon (sound_stream_update avec samples() = 1). Une minuterie dont la période change à l'instant t
// a pour échéance t + période (t = (n-1) × d pour une écriture planifiée « avant n ») ; période 0 = arrêtée.
// ROM : rom(a) = (h ^ (h >> 15)) & 0xFF, h = a × 0x9E3779B1 (u32), pour a < 0x200000 ; 0 au-delà.
// Compilation : g++ -O2 -std=c++17 -Itools/ics2115_shim -Iref/mame-sound tools/ics2115_golden.cpp ref/mame-sound/ics2115.cpp -o ics2115_golden
#include "emu.h"
#include "ics2115.h"
#include <cstdio>
std::vector<u8> g_ics_rom;
int g_irq_line = 0;
static const machine_config cfg;
struct Ics : ics2115_device {
  Ics() : ics2115_device(cfg, "ics", nullptr, 33868800) {}
  void start() { device_start(); }
  void rst() { device_reset(); }
  void gen() { m_shim_stream.n = 1; m_shim_stream.acc[0][0] = m_shim_stream.acc[1][0] = 0; sound_stream_update(m_shim_stream); }
};
enum Kind { W16, WHI, WLO, RDREG };
struct Op { int before; Kind k; u8 reg; u16 val; };
static void run(const char *name, int n, std::vector<Op> ops) {
  Ics ics; ics.start(); ics.rst(); g_irq_line = 0;
  u64 due[2] = {0, 0}, per[2] = {0, 0};
  std::vector<s32> out; std::vector<u8> st, irq; size_t oi = 0;
  for (int k = 1; k <= n; k++) {
    const u64 d = 33868800 / ics.m_shim_stream.rate;
    const u64 tprev = (u64)(k - 1) * d;
    while (oi < ops.size() && ops[oi].before <= k) {
      const Op &o = ops[oi++];
      ics.write(1, o.reg);
      if (o.k == W16) { ics.write(2, o.val & 0xff); ics.write(3, o.val >> 8); }
      else if (o.k == WHI) ics.write(3, o.val >> 8);
      else if (o.k == WLO) ics.write(2, o.val & 0xff);
      else { (void)ics.read(2); (void)ics.read(3); }
      for (int i = 0; i < 2; i++) if (ics.timers[i]->period != per[i]) { per[i] = ics.timers[i]->period; due[i] = tprev + per[i]; }
    }
    const u64 d2 = 33868800 / ics.m_shim_stream.rate;   // le mode voix peut avoir changé
    const u64 t = (u64)k * d2;
    for (;;) {   // minuteries échues, chronologiquement (à égalité : minuterie 0 d'abord)
      int best = -1;
      for (int i = 0; i < 2; i++) if (per[i] && due[i] <= t && (best < 0 || due[i] < due[best])) best = i;
      if (best < 0) break;
      ics.timer_cb(best); due[best] += per[best];
    }
    ics.gen();
    out.push_back(ics.m_shim_stream.acc[0][0]); out.push_back(ics.m_shim_stream.acc[1][0]);
    st.push_back(ics.read(0)); irq.push_back((u8)g_irq_line);
  }
  std::string b = std::string("tests-data/ics2115/") + name;
  FILE *f = fopen((b + "_o.bin").c_str(), "wb"); fwrite(out.data(), 4, out.size(), f); fclose(f);
  f = fopen((b + "_s.bin").c_str(), "wb"); fwrite(st.data(), 1, st.size(), f); fclose(f);
  f = fopen((b + "_i.bin").c_str(), "wb"); fwrite(irq.data(), 1, irq.size(), f); fclose(f);
  long nz = 0; for (auto x : out) nz += x != 0;
  long hist = 0; for (auto x : irq) hist += x;
  printf("%-12s n=%d non-zero=%ld irq-samples=%ld L[200]=%d R[200]=%d\n", name, n, nz, hist, out[398], out[399]);
}
// Programmation d'une voix (sélection 0x4F puis registres). addr, end en octets ; fc 6.9 ; conf = registre 0x00 (octet haut) ; vctl = 0x0D.
static void voice(std::vector<Op> &v, int before, int osc, u32 start, u32 end, u32 addr, u16 fc, u8 conf, u16 volacc, u8 pan, u8 vctl,
                  u8 vstart = 0, u8 vend = 0, u8 vinc = 0, u8 saddr = 0) {
  v.push_back({before, W16, 0x4f, (u16)osc});
  v.push_back({before, W16, 0x01, fc});
  v.push_back({before, W16, 0x02, (u16)((start << 12) >> 16)});
  v.push_back({before, WHI, 0x03, (u16)(((start << 12) >> 8) << 8)});
  v.push_back({before, W16, 0x04, (u16)((end << 12) >> 16)});
  v.push_back({before, WHI, 0x05, (u16)(((end << 12) >> 8) << 8)});
  v.push_back({before, W16, 0x0a, (u16)((addr << 12) >> 16)});
  v.push_back({before, W16, 0x0b, (u16)((addr << 12) & 0xfff8)});
  v.push_back({before, WHI, 0x06, (u16)(vinc << 8)});
  v.push_back({before, WLO, 0x07, vstart});
  v.push_back({before, WLO, 0x08, vend});
  v.push_back({before, W16, 0x09, volacc});
  v.push_back({before, WHI, 0x0c, (u16)(pan << 8)});
  v.push_back({before, WHI, 0x0d, (u16)(vctl << 8)});
  v.push_back({before, WHI, 0x11, (u16)(saddr << 8)});
  v.push_back({before, WHI, 0x00, (u16)(conf << 8)});
  v.push_back({before, WHI, 0x10, 0x0000});   // key on
}
int main() {
  g_ics_rom.resize(0x200000);
  for (u32 a = 0; a < g_ics_rom.size(); a++) { u32 h = a * 0x9E3779B1u; h ^= h >> 15; g_ics_rom[a] = (u8)h; }
  // conf : bit0 ulaw, bit1 stop, bit2 8 bits, bit3 boucle, bit4 boucle bidirectionnelle, bit5 IRQ, bit6 sens inverse
  run("silence", 1000, {});
  { std::vector<Op> v; voice(v, 1, 0, 0x1000, 0x1800, 0x1000, 0x0800, 0x04, 0xF000, 0x7f, 0x01); run("pcm8", 1500, v); }
  { std::vector<Op> v; voice(v, 1, 0, 0x2000, 0x2400, 0x2000, 0x0300, 0x08, 0xE000, 0x20, 0x01); run("pcm16_loop", 3000, v); }
  { std::vector<Op> v; voice(v, 1, 0, 0x3000, 0x3200, 0x3000, 0x0500, 0x01 | 0x08 | 0x10, 0xD000, 0xe0, 0x01); run("ulaw_bidir", 3000, v); }
  { std::vector<Op> v; voice(v, 1, 0, 0x4000, 0x4400, 0x4000, 0x0400, 0x04 | 0x08, 0x2000, 0x7f, 0x08, 0x10, 0xF0, 0x45); run("vol_env", 3000, v); }
  { std::vector<Op> v; voice(v, 1, 0, 0x5000, 0x5100, 0x5000, 0x0800, 0x04 | 0x20, 0xF000, 0x7f, 0x01);
    v.push_back({200, RDREG, 0x0f, 0}); run("irq_osc", 400, v); }
  { std::vector<Op> v; v.push_back({1, WLO, 0x4a, 0x01}); v.push_back({1, WLO, 0x42, 0x03}); v.push_back({1, WLO, 0x40, 0x40});
    v.push_back({100, RDREG, 0x40, 0}); v.push_back({300, WLO, 0x43, 0x21}); v.push_back({300, WLO, 0x41, 0x10}); v.push_back({300, WLO, 0x4a, 0x03});
    v.push_back({500, RDREG, 0x41, 0}); run("timers", 1000, v); }
  { std::vector<Op> v; voice(v, 1, 0, 0x6000, 0x7000, 0x6000, 0x0400, 0x04 | 0x08, 0xF000, 0x00, 0x01);
    voice(v, 1, 1, 0x8000, 0x9000, 0x8000, 0x0600, 0x08, 0xC000, 0xff, 0x01);
    voice(v, 50, 2, 0xA000, 0xB000, 0xA000, 0x0200, 0x01 | 0x08, 0xE800, 0x40, 0x01);
    voice(v, 100, 31, 0x10000, 0x10800, 0x10000, 0x0400, 0x04, 0xF800, 0x7f, 0x01, 0, 0, 0, 1);
    v.push_back({800, W16, 0x4f, 1}); v.push_back({800, WHI, 0x10, 0x0f00});   // arrêt de la voix 1
    run("multi", 2000, v); }
  { std::vector<Op> v; v.push_back({1, WHI, 0x0e, 23 << 8});
    voice(v, 1, 0, 0x1000, 0x1400, 0x1000, 0x0400, 0x04 | 0x08, 0xF000, 0x50, 0x01);
    voice(v, 1, 23, 0x2000, 0x2400, 0x2000, 0x0300, 0x08, 0xF000, 0xb0, 0x01); run("voices24", 2000, v); }
  return 0;
}
