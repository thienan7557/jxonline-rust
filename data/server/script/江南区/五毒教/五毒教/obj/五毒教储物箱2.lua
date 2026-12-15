--西南南区 五毒教 储物箱2

function main(sel)
	OpenBox();		--弹出储物箱物品框和玩家物品框，以便于玩家进行物品和金钱的存取
	if (GetFaction() == "五毒教") then
		SetRevPos(183, 71);		--设置重生点
	end
end;
