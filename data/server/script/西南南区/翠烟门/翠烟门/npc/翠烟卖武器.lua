--翠烟门 卖兵器的弟子对话
-- T2-sects: cắt Include g_task/g_dialog và nhánh DailogClass/GetLastDiagNpc/GetLocalDate/GetNpcName/GetLastFactionNumber (hệ dailogsys/activitysys chưa cài); giữ nguyên lời thoại + 2 lựa chọn gốc bằng Say
function main(sel)
	Uworld36 = GetByte(GetTask(36),2)
	if (GetFaction() == "翠烟门") or (Uworld36 == 127) or (GetLastFactionNumber and GetLastFactionNumber() == 5) then
		Say("Công phu của bổn môn quan trọng là biến hoá khôn lường, không như những võ công tâm thường khác.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh, binh khí của bổn môn chỉ dành cho tỷ muội đồng môn.")
	end
end;

function yes()
Sale(66)
end;

function no()
end;
