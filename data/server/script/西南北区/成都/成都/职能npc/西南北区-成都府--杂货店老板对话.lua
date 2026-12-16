--西南北区 成都府 杂货店老板对话 
--author: yuanlan	
--date: 2003/5/23
-- Update: Dan_Deng(2003-08-12)
Include("\\script\\global\\global_zahuodian.lua");

function main(sel)
	UTask_em = GetTask(1);
	UTask_tm = GetTask(2);
	if (UTask_em == 30*256+50) then 		--峨嵋派穆云慈30级任务
		Say("Đùi gà nướng còn nóng hỏi vừa mới lấy trong bếp. 50 lượng bạc một cái, có muốn lấy không?", 3, "Ta muốn mua một cái đùi gà. /chicken", "Ta muốn mua hàng hóa khác /yes", "Không giao dịch/no")
	elseif ((UTask_em == 40*256+50) and (GetByte(GetTask(29),1) == 1)) then		--峨嵋派40级任务
		Say("Có loại trâm bạc kiểu mới nhất, đắt hàng lắm, chỉ có 200 lượng bạc, rẻ làm sao, mua một cây nhé!", 3, "Mua Ngân Trâm /hairpin", "Mua hàng hoá khác /yes", "Không giao dịch/no")
	elseif (UTask_tm == 10*256+40) then		--唐门唐鹤10级任务
		Say("Chiếc nhẫn mã não này rất đẹp, 500 lương bạc một chiếc. Không mua sẽ hối hận!", 3, "Mua nhẫn Mã não. /ring", "Giao dịch/yes", "Không giao dịch/no")
	else
		local Buttons = store_sel_extend();
		Say("ở đây ta bán đủ chủng loại hàng hóa,xin hãy chọn lựa, xem có gì dùng được không?", getn(Buttons), Buttons);
	end
end;

function chicken()
	if (GetCash() >= 50) then
		Pay(50)
		AddEventItem(119)
		Msg2Player("Mua được đùi gà. ")
		AddNote("Mua được đùi gà ở tiệm tạp hoá Thành Đô ")
	else
		Say("Có đủ tiền rồi hãy đến mua đi, hãy xem những món hàng khác trước đi.", 2, "Giao dịch/yes", "Không giao dịch/no")		
	end
end;

function hairpin()
	if (GetCash() >= 200) then
		Pay(200)
		AddEventItem(63)
		Msg2Player("Mua được Ngân Trâm ")
--		SetTask(29, 4)
		AddNote("Mua được Ngân Trâm ở tiệm tạp hóa Thành Đô ")
	else
		Say("Có đủ tiền rồi hãy đến mua đi, hãy xem những món hàng khác trước đi.", 2, "Giao dịch/yes", "Không giao dịch/no")		
	end
end;


function ring()
	if (GetCash() >= 500) then
		Pay(500)
		AddEventItem(165)
		Msg2Player("Mua được chiếc nhẫn Mã não ")
		AddNote("Mua được chiếc nhẫn Mã não ở tiệm tạp hoá Thành Đô ")
	else
		Say("Có đủ tiền rồi hãy đến mua đi, hãy xem những món hàng khác trước đi.", 2, "Giao dịch/yes", "Không giao dịch/no")		
	end
end;

function yes()
Sale(14);  		--弹出交易框
end;

function BuyChristmasCard()
	Sale(97);
end

function no()
end;
