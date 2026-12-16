--中原北区 天忍教 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld30 = GetByte(GetTask(30),1)
	if (GetFaction() == "天忍教") or (Uworld30 == 127) then
		Say("Đây đều là do Cung nữ trong cung làm ra, ngươi xem, thủ công rất tinh xảo...", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Giáo chủ có lệnh, trang bị của bổn giáo chỉ bán cho các đệ tử.")
	end
end;

function yes()
Sale(61)
end;

function no()
end;
