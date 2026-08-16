Effect = {}
Effect.__index = Effect

Effect.name = "Spiral"

-- One complete turn is represented by 1.0.  This keeps the values passed to
-- Base:getcolor in the same range regardless of the keyboard dimensions.
Effect.TAU = 2 * math.pi

function Effect:new(params)
    local self = setmetatable({}, Effect)

    self.xcenter = (params.width - 1) / 2
    self.ycenter = (params.height - 1) / 2

    self.position = 0
    self.speed = 0.001
    return self
end

function Effect:render(params)
    local lights = params.lights
    local result = {}

    for i, light in ipairs(lights) do
        if not light.enabled then
            result[i] = Color.black()
        else
            -- atan(y, x) gives the angle of this key relative to the keyboard's
            -- centre.  Converting it to a 0..1 scale maps the palette into a
            -- conic gradient; position rotates that gradient over time.
            local dx = light.x - self.xcenter
            local dy = light.y - self.ycenter
            local angle = math.atan(dy, dx) / Effect.TAU

            result[i] = Base:getcolor(angle + self.position)
        end
    end

    return result
end

function Effect:update(params)
    self.position = (self.position + self.speed) % 1
end
