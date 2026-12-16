--西北南区 凤翔府 杂货店老板对话
Include("\\script\\global\\global_zahuodian.lua");

function main(sel)
	local Buttons = store_sel_extend();
	Say("Bổn tiệm tuy nhỏ nhưng thứ gì cũng có. Khách quan muốn mua gì?", getn(Buttons), Buttons);
end;


function yes()
Sale(20); 		--弹出交易框
end;

function BuyChristmasCard()
	Sale(97);
end


function no()
end;

