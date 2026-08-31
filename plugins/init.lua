-- Welcome to FlashFM Plugins!
-- This script is automatically loaded when FlashFM starts.

local counter = 0

function flashfm_on_event(event_name, data)
    if event_name == "app_started" then
        flashfm.notify("Welcome to FlashFM! Plugins loaded successfully.")
    end
    
    if event_name == "key_pressed" then
        -- You can do anything in response to keys!
        if data == "Char('h')" then
            flashfm.notify("Lua: You pressed 'h' to go back!")
        end
    end
end
