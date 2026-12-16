--中原南区 稻香村 杂货店老板对话
Include("\\script\\global\\global_zahuodian.lua");

function main(sel)
	local buttons = store_sel_village_extend();
		Say("Hàng hóa mọi miền tiệm ta đều có!",getn(buttons), buttons);
end;


function yes()
Sale(90);   			--弹出交易框
end;


function no()
end;