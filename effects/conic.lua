Effect = {}
Effect.__index = Effect

Effect.name = "Conic"
Effect.ERROR = 0.0001

function Effect:new(params)
    local self = setmetatable({}, Effect)

    self.xcenter = (params.width - 1) / 2
    self.ycenter = (params.height - 1) / 2

    self.position = 0
    self.speed = 1
    self.bandwidth = 300
    return self
end

function Effect:render(params)
    local lights = params.lights
    local colors = params.colors
    local lastcolors = params.lastcolors

    local result = {}

    for i, light in ipairs(lights) do
        local distancefromcenter = math.sqrt((light.x - self.xcenter) ^ 2 + (light.y - self.ycenter) ^ 2) * 100

        local scale = (distancefromcenter - self.position) / self.bandwidth / #colors

        result[i] = Base:getcolor(scale)
    end

    return result
end

function Effect:update(params)
    local colors = params.colors

    self.position = self.position + self.speed
    self.position = self.position % (self.bandwidth * #colors)
end
