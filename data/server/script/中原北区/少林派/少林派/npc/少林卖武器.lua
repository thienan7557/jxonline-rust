--少林派 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮
-- Update: xiaoyang(2004\4\23) 加入采集矿石任务，可重复加声望

Include("\\script\\global\\repute_head.lua")

function main(sel)
	Uworld38 = GetByte(GetTask(38),2)
	Uworld131 = GetTask(131)
	if (Uworld131 == 10) and (GetItemCount(138) >= 5) and (GetItemCount(121) >= 5) and (GetItemCount(118) >=5) then
		Talk(1,"U131_prise","Đại sư! Các loại khoáng thạch tại hạ đã đem đến, xin hãy xem qua.","Khoáng thạch này.....cám ơn ngươi!")
	elseif (GetFaction() == "少林派") or (Uworld38 == 127) then
		if (GetLevel() >= 20) and (GetReputeLevel(GetRepute()) >=4) and ((Uworld131 < 10) or ((GetGameTime() > Uworld131) and (Uworld131 > 255))) then
			Say("Bổn tự nằm trong phạm vi của Kim quốc, các thợ rèn xung quang cách 100 dặm được lệnh của Đại Kim không được bán binh khí khoáng thạch cho Thiếu Lâm. Hiện vũ khí trong chùa đã rỉ sét cả, nếu quân Kim tấn công đến, e rằng không chống đỡ được. Ta cần Từ Thiết Khoáng, Lượng Ngân Khoáng, Xích Đồng Khoáng.",3,"Đồng ý đi thu thập khoáng thạch. /yes1","Tại hạ muốn mua vài loại binh khí. /yes","Tại hạ còn chuyện khác phải làm, lần sau sẽ đối thoại. /no")
		else
			Say("Võ công Thiếu Lâm vang danh thiên hạ, nhưng nếu không có vũ khí thì công phu nào cũng thành vô dụng.", 2, "Giao dịch/yes", "Không giao dịch/no")
		end
	else
		Talk(1,"","Chưởng môn có lệnh, vũ khí bổn phái chỉ bán cho đồng môn")
	end
end;

function yes()
	Sale(69)
end;

function yes1()
	Talk(2,"","Thiếu Lâm nắm giữ vận mệnh võ lâm đã mấy trăm năm nay, tại hạ nguyện phục vụ hết mình!","Phật từ bi, Thiếu Lâm cần ngươi giúp đỡ! Hãy giúp tiểu tăng tìm Từ Thiết Khoáng, Lượng Ngân Khoáng, Xích Đồng Khoáng mỗi loại năm viên.")
	SetTask(131,10)
	Msg2Player("Đồng ý giúp Thiếu Lâm phái đi tìm Từ Thiết Khoáng, Lượng Ngân khoáng, Xích Đồng khoáng mỗi loại 5 viên. ")
end

function U131_prise()
	for i=1,5 do
		DelItem(138)
		DelItem(121)
		DelItem(118)
	end
	SetTask(131,GetGameTime()+14400)
	i = GetReputeLevel(GetRepute()) + 2
	AddRepute(i)
	Msg2Player("Giao khoáng thạch cho Trừng Mạt, hoàn thành nhiệm vụ. Danh vọng của bạn tăng thêm "..i.."điểm.")
end

function no()
end;
