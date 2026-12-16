--中原北区 汴京府 杂货店老板对话
Include("\\script\\global\\global_zahuodian.lua");

function main(sel)
	local Buttons = store_sel_extend();
	Say("Khách quan cần gì? Hiện giờ thế đạo hỗn loạn sống được qua ngày thật không dễ, tiệm ta thứ gì cũng rẻ, muốn mua thứ gì?", getn(Buttons), Buttons);
end;


function yes()
Sale(8);  			--弹出交易框
end;

function BuyChristmasCard()
	Sale(97);
end


function no()
end;


