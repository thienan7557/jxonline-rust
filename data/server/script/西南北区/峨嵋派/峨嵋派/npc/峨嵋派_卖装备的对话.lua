--西南北区 峨嵋派 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld36 = GetByte(GetTask(36),1)
	if (GetFaction() == "峨嵋派") or (Uworld36 == 127) then
		Say("Quần áo giày nón này là do các tỷ muội của bổn môn làm ra. Rất thích hợp cho tỷ muội Nga Mi phái", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: trang bị môn phái chỉ bán cho tỷ muội đồng môn!")
	end
end;

function yes()
Sale(52)
end;

function no()
end;
