Effect = {}
Effect.__index = Effect

Effect.name = "Wave"
Effect.ERROR = 0.0001

function Effect:new(params)
    local self = setmetatable({}, Effect)
    self.position = 0
    self.speed = 0.5
    self.bandwidth = 500
    self.angle = 100
    return self
end

function Effect:render(params)
    local lights = params.lights
    local colors = params.colors

    local theta = self.angle * 2 * math.pi

    local dx = math.cos(theta)
    local dy = -math.sin(theta)

    if math.abs(dx) < Effect.ERROR then
        dx = 0
    end
    if math.abs(dy) < Effect.ERROR then
        dy = 0
    end

    local result = {}

    for i, light in ipairs(lights) do
        local d = light.x * dx + light.y * dy
        local scale = (d - self.position) / self.bandwidth

        local color = Base:getcolor(scale)

        result[i] = color
    end

    return result
end

function Effect:update(params)
    local colors = params.colors

    self.position = self.position + self.speed
    local period = self.bandwidth * #colors

    if period > 0 then
        self.position = self.position % period
    end
end