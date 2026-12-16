--两湖区 天王帮 卖药的帮众对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld38 = GetByte(GetTask(38),1)
	if (GetFaction() == "天王帮") or (Uworld38 == 127) then
		Say("Các dược lịêu này là sống ở trên đảo tự sinh tự lớn, cầm máu dưỡng khí cực kỳ hữu hiệu", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: Dược phẩm của bổn bang chỉ bán cho huynh đệ đồng môn")
	end
end;

function yes()
Sale(59);  			
end;

function no()
end;






