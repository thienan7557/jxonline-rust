--中原北区 天忍教 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld30 = GetByte(GetTask(30),1)
	if (GetFaction() == "天忍教") or (Uworld30 == 127) then
		Say("Loại vũ khí này đều do thợ rèn giỏi nhất Kim quốc làm ra, đều là hàng tốt.", 2, "Giao dịch/yes", "Không giao dịch/no");
	else
		Talk(1,"","Giáo chủ có lệnh, vũ khí của bổn giáo chỉ bán cho các đệ tử trung thành.")
	end
end;

function yes()
Sale(60)
end;

function no()
end;
