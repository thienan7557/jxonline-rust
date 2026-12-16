local function tiejiang_show(args)
	local msg = args[1] or TIEJIANG_DIALOG
	msg = string.gsub(msg, "<dec>", "")
	msg = string.gsub(msg, "<npc>", "")
	local opts = {}
	for i = 2, #args do
		tinsert(opts, args[i])
	end
	tinsert(opts, "Giao dịch/yes")
	tinsert(opts, "Nhân tiện ghé qua thôi/no")
	Say(msg, getn(opts), opts)
end

function tiejiang_city(...)
	tiejiang_show({...})
end

function tiejiang_village(...)
	tiejiang_show({...})
end

function no()
end
