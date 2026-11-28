-- Script MAME (0.287) de diagnostic : à la trame CPS_FRAMES, écrit la plage 68000 CPS_RANGE (défaut
-- "900000-907FFF", mots grand-boutistes) dans le fichier CPS_DUMP, puis quitte.
local target = tonumber(os.getenv("CPS_FRAMES") or "120")
local path = os.getenv("CPS_DUMP") or "vram.bin"
local lo, hi = string.match(os.getenv("CPS_RANGE") or "900000-907FFF", "(%x+)-(%x+)")
lo, hi = tonumber(lo, 16), tonumber(hi, 16)
local count = 0
local space = manager.machine.devices[":maincpu"].spaces["program"]
ng_dump_subscription = emu.add_machine_frame_notifier(function()
  count = count + 1
  if count == target then
    local f = io.open(path, "wb")
    for a = lo, hi - 1, 2 do
      local w = space:read_u16(a)
      f:write(string.char((w >> 8) & 0xFF, w & 0xFF))
    end
    local r = function(a) return space:read_u16(a) end
    f:close()
    print(string.format("bg scroll y=%04X x=%04X tx y=%04X x=%04X", r(0xB02000), r(0xB03000), r(0xB05000), r(0xB06000)))
    manager.machine:exit()
  end
end)
