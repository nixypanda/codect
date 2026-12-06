-- Opt-in: nvim --headless -u NONE -l editors/nvim/bench/flat_outline.lua
-- Count Lua instructions instead of timing them. Flat declarations have no
-- ancestors, annotations, or parent lookups to account for superlinear work.
local outline = dofile("editors/nvim/lua/codect/outline.lua")
jit.off()
local function measure(n)
  local entries = {}
  for i = 1, n do
    entries[i] = { stable_key = tostring(i), kind = "function", span = { start_line = i, end_line = i } }
  end
  local ticks = 0
  debug.sethook(function()
    ticks = ticks + 1
  end, "", 1000)
  local result = outline.build({ outline = entries })
  debug.sethook()
  assert(#result.list == n)
  return ticks
end

local small = measure(256)
local large = measure(1024)
assert(large < 9 * small, ("4x flat outline: %d -> %d thousand instructions (%.1fx)"):format(small, large, large / small))
