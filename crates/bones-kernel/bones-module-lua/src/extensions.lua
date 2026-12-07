-- Behaviours a script implements. The gameplay module calls
-- `bones._extension` directly; each reply lists what to do.
local behaviours = {}
local memories = {}

local phases = { input = 0, pre_physics = 1, physics = 2, post_physics = 3, presentation = 4 }

function bones.behaviour(name, spec)
	behaviours[name] = spec
	bones.publish("gameplay/script-behaviour", bones.messages.encode("gameplay/script-behaviour", {
		phase = phases[spec.phase or "pre_physics"],
		priority = spec.priority or 0,
		moves = spec.moves == true,
		name = name,
	}))
end

-- What a behaviour sees of its entity, and the requests it collects.
local function context(request, memory)
	local reply = {}
	local function add(list, item)
		reply[list] = reply[list] or {}
		table.insert(reply[list], item)
	end
	local ctx = {
		entity = request.entity,
		params = request.params,
		position = request.position,
		velocity = request.velocity,
		target = request.target,
		health = request.health,
		busy = request.busy,
		machine_state = request.machine_state,
		components = request.components or {},
		memory = memory,
	}
	function ctx:propose(vx, vy, priority)
		reply.velocity = { vx = vx, vy = vy, priority = priority or 0 }
	end
	function ctx:emit(name, entity, data)
		add("events", { name = name, entity = entity or 0, data = data })
	end
	function ctx:set(name, value, entity)
		add("components", { entity = entity, name = name, value = value })
	end
	function ctx:effect(name, id, params)
		add("effects", { name = name, id = id, params = params })
	end
	function ctx:sound(id, volume)
		add("sounds", { id = id, volume = volume or 1 })
	end
	function ctx:damage(target, amount)
		add("damage", { target = target, amount = amount or 1 })
	end
	function ctx:shoot(shot)
		add("shots", {
			vx = shot.vx,
			vy = shot.vy,
			kind = shot.kind,
			life = shot.life or 2,
			radius = shot.radius or 12,
			damage = shot.damage or 1,
		})
	end
	function ctx:attack(seconds)
		reply.attack = seconds
	end
	function ctx:animate(state)
		reply.animate = state
	end
	function ctx:disable(name)
		add("disable", name)
	end
	function ctx:enable(name)
		add("enable", name)
	end
	return ctx, reply
end

local function behaviour(request)
	local spec = behaviours[request.name]
	if not spec then
		return { gone = true }
	end
	local method = request.method
	if method == "configure" then
		local problem = spec.configure and spec.configure(request.params)
		return problem and { error = tostring(problem) } or {}
	end
	local key = request.entity .. " " .. request.name
	if method == "attach" or not memories[key] then
		memories[key] = {}
	end
	local ctx, reply = context(request, memories[key])
	if method == "attach" and spec.attach then
		spec.attach(ctx)
	elseif method == "tick" and spec.tick then
		spec.tick(ctx, request.dt)
	elseif method == "event" and spec.event then
		spec.event(ctx, request.event)
	elseif method == "hit" and spec.hit then
		spec.hit(ctx)
	end
	return reply
end

function bones._extension(request)
	if request.extension == "behaviour" then
		return behaviour(request)
	end
	return { error = "unknown extension" }
end
