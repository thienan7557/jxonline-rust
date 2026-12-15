--中原南区 丐帮 储物箱1

function main(sel)
	OpenBox();		--弹出储物箱物品框和玩家物品框，以便于玩家进行物品和金钱的存取
	if (GetFaction() == "丐帮") then
		SetRevPos(115, 53);		--设置重生点
	end
end;