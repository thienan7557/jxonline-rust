--两湖区 天王帮 卖装备的帮众对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld38 = GetByte(GetTask(38),1)
	if (GetFaction() == "天王帮") or (Uworld38 == 127) then
		Say("Các huynh đệ bổn bang cả ngày chạy đông chạy tây không thể không có một bộ trang bị tốt", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: trang bị của bổn bang chỉ bán cho huynh đệ đồng môn")
	end
end;

function yes()
Sale(58);  			
end;

function no()
end;






