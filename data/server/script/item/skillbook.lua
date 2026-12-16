-- 技能
-- T2-sects: bỏ IncludeLib("SETTING") — engine Rust không có IncludeLib và file không dùng hằng số nào từ SETTING
Include("\\script\\global\\login_head.lua")
-- ItemParticular={MagicID,IniLevel, NeedFaction, BookName, SkillName}
local faction_skill_list = {
	[0] = {[90] = {318, 319, 321}, [120] = {709}, [150] = {1055, 1056, 1057},},
	[1] = {[90] = {322, 325, 323}, [120] = {708}, [150] = {1058, 1059, 1060},},
	[2] = {[90] = {339, 302, 342, 351,}, [120] = {710}, [150] = {1069, 1070, 1071, 1110},},
	[3] = {[90] = {353, 355, 390}, [120] = {711}, [150] = {1066, 1067},},
	[4] = {[90] = {380, 328, 332}, [120] = {712}, [150] = {1061, 1062, 1114},},
	[5] = {[90] = {336, 337}, [120] = {713}, [150] = {1063, 1065},},
	[6] = {[90] = {357, 359}, [120] = {714}, [150] = {1073, 1074}},
	[7] = {[90] = {361, 362, 391}, [120] = {715}, [150] = {1075, 1076},},
	[8] = {[90] = {365, 368}, [120] = {716}, [150] = {1078, 1079},},
	[9] = {[90] = {372, 375, 394}, [120] = {717}, [150] = {1080, 1081},},
}

sbook_list =
{	-- 格式：{技能ID, 技能等级, 帮派ID, 所需级别, 技能书名称, 技能名称}
	[27] = {302, 1, 2, 80, "'Tụ Tiễn thuật. Bạo Vũ Lê Hoa' ",	"Bạo Vũ Lê Hoa"},
	[28] = {351, 0, 2, 80, "'Hãm Tĩnh thuật. Loạn Hoàn Kích' ",	"Loạn Hoàn Kích"},
	[33] = {365, 1, 8, 80, "Thái Cực Quyền Phổ- Quyển 3 ",	"Thiên Địa Vô Cực "},
	[34] = {368, 1, 8, 80, "'Thái Cực Kiếm Phổ. Quyển 2' ",	"Nhân Kiếm Hợp Nhất  "},
	[35] = {361, 1, 7, 80, "'Vân Long Kích. Mâu pháp' ",		"Vân Long Kích"},
	[36] = {362, 1, 7, 80, "'Lưu Tinh. Đao pháp' ",		"Thiên Ngoại Lưu Tinh"},
	[37] = {325, 1, 1, 80, "'Thiên Vương Chùy Pháp. Quyển 1' ",	"Truy Phong Quyết "},
	[38] = {323, 1, 1, 80, "Thiên Vương Thương pháp- Quyển 2 ", 	"Truy Tinh Trục Nguyệt "},
	[39] = {322, 1, 1, 80, "Thiên Vương Đao pháp - Quyển 3 ",	"Phá Thiên Trảm "},
	[40] = {336, 1, 5, 80, "'Thúy Yên Đao pháp' ",			"Băng Tung Vô ảnh "},
	[41] = {337, 1, 5, 80, "'Thúy Yên Song đao' ",			"Băng Tâm Tiên Tử  "},
	[42] = {328, 1, 4, 80, "'Diệt Kiếm Mật Tịch' ",			"Tam Nga Tề Tuyết "},
	[43] = {380, 1, 4, 80, "'Nga Mi Phật Quang Chưởng Mật Tịch' ",	"Phong Sương Toái ảnh "},
	[45] = {339, 1, 2, 80, "'Phi Đao thuật. Nhiếp Hồn Nguyệt ảnh' ",	"Nhiếp Hồn Nguyệt ảnh"},
	[46] = {342, 1, 2, 80, "'Phi Tiêu thuật. Cửu Cung Phi Tinh' ",	"Cửu Cung Phi Tinh"},
	[47] = {353, 1, 3, 80, "'Ngũ Độc Chưởng Pháp. Quyển 1' ",	"Âm Phong Thực Cốt "},
	[48] = {355, 1, 3, 80, "'Ngũ Độc Đao pháp. Quyển 2' ",	"Huyền Âm Trảm "},
	[49] = {390, 0, 3, 80, "'Ngũ Độc Nhiếp Tâm thuật. Quyển 3' ",	"Đoạn Cân Hủ Cốt "},
	[50] = {372, 1, 9, 80, "'Ngự Phong thuật' ",			"Ngạo Tuyết Tiêu Phong "},
	[51] = {375, 1, 9, 80, "'Ngự Lôi thuật' ",			"Lôi động Cửu Thiên "},
	[52] = {394, 0, 9, 80, "'Ngự Tâm thuật' ",			"Túy Tiên Tá Cốt"},
	[53] = {391, 0, 7, 80, "Nhiếp Hồn - Trước Chú ",		"Nhiếp Hồn Loạn Tâm "},
	[54] = {357, 1, 6, 80, "'Cái Bang Chưởng Pháp' ",			"Phi Long Tại Thiên "},
	[55] = {359, 1, 6, 80, "Cái Bang Côn Pháp ",			"Thiên Hạ Vô Cẩu "},
	[56] = {318, 1, 0, 80, "'Thiếu Lâm Quyền Pháp. Quyển 1' ",	"Đạt Ma Độ Giang"},
	[57] = {319, 1, 0, 80, "'Thiếu Lâm Côn pháp. Quyển 2' ",	"Hoành Tảo Thiên Quân"},
	[58] = {321, 1, 0, 80, "'Thiếu Lâm Đao pháp. Quyển 3' ",	"Vô Tướng Trảm "},
	[59] = {332, 0, 4, 80, "'Phổ Độ Mật Tịch' ",			"Phổ Độ Chúng Sinh "},
}

function CheckIsCanGet150SkillTask()
	-- сng skill 150 Banynavy
	if 1>0 then
		return
	end
	--Mở nhiệm vụ nhận kỹ năng 150 - Modified By NgaVN - 20121207
	local nValue = GetTask(2885)
	if nValue > 0 then
		return
	end
	--Chỉnh sửa nhận nv kỹ năng 150 phải trùng sinh 2 trở lên - Modified By NgaVN - 20121207
	local nTransLife = ST_GetTransLifeCount()
	local nHaveTSFlag = 0;
	if(nTransLife > 1 ) then
		nHaveTSFlag = 1
	end
	
	local nFact = GetLastFactionNumber()
	if nFact == nil or nFact < 0 or  nFact > 9 then
		return
	end
	local tb90Skill = %faction_skill_list[nFact][90]
	local nHave90SkillFlag = 0
	for i = 1, getn(tb90Skill) do
		if HaveMagic(tb90Skill[i]) >= 0 then
			nHave90SkillFlag = 1 
			break
		end
	end
	local tb120Skill = %faction_skill_list[nFact][120]
	local nHave120SkillFlag = 0
	for i = 1, getn(tb120Skill) do
		if HaveMagic(tb120Skill[i]) >= 0 then
			nHave120SkillFlag = 1 
			break
		end
	end
	local tb150Skill = %faction_skill_list[nFact][150]
	local nHave150SkillFlag = 0
	for i = 1, getn(tb150Skill) do
		if HaveMagic(tb150Skill[i]) >= 0 then
			nHave150SkillFlag = 1 
			break
		end
	end 
	if nHave150SkillFlag == 0 then
		if nHaveTSFlag ==1 and nHave90SkillFlag == 1 and nHave120SkillFlag == 1 and GetLevel() >= 150 then
			Msg2Player("<color=yellow>Bây giờ ngươi có thể nhận nhiệm vụ kỹ năng cấp 150 <enter>")
		else
			local szMsg = "Ngươi muốn nhận nhiệm vụ kỹ năng 150 cần phải"
			local nFlag = 0
			
			if nHave90SkillFlag == 0 then
				if nFlag == 1 then
					szMsg = format("%s,", szMsg) 
				end
				szMsg = format("%s học được kỹ năng cấp 90", szMsg) 
				nFlag = 1
			end
			if nHave120SkillFlag == 0 then
				if nFlag == 1 then
					szMsg = format("%s,", szMsg) 
				end
				szMsg = format("%s học được kỹ năng cấp 120", szMsg) 
				nFlag = 1
			end
			
			---Chỉnh sửa nhận nv kỹ năng 150 phải trùng sinh 2 trở lên - Modified By NgaVN - 20121207
			if nHaveTSFlag == 0 then
				if nFlag == 1 then
					szMsg = format("%s,", szMsg) 
				end
				szMsg = format("%s Trùng sinh 2 trở lên", szMsg) 
				nFlag = 1
			end
			
			if GetLevel() < 150 then
				if nFlag == 1 then
					szMsg = format("%s,", szMsg) 
				end
				szMsg = format("%s đạt đến cấp 150", szMsg) 
				nFlag = 1
			end
			szMsg = format("<color=yellow>%s<color>", szMsg)
			Msg2Player(szMsg)
		end
	end
end

function LearnSkillByBook(index, list)

	if(GetLastFactionNumber() ~= list[index][3]) then							-- 不是指定门派
		Msg2Player("Bạn cầm lấy "..list[index][5].."Nghiên cứu cả nửa ngày, kết quả cũng không lĩnh ngộ được gì ")
		return 1
	end
	if(GetLevel() < list[index][4]) then							-- 但未到指定级别
		Msg2Player("Bạn cầm lấy "..list[index][5].."Nghiên cứu cả nửa ngày, kết quả lĩnh ngộ rất ít. ")
		return 1
	end
	if(HaveMagic(list[index][1]) ~= -1) then							-- 已学过该技能
		Msg2Player("Bạn đã cầm "..list[index][5].."Nghiền tới ngẫm lui, nhưng cũng không học được gì trong đó ")
		return 1
	end

	AddMagic(list[index][1], list[index][2])										-- 学会技能
	
	CheckIsCanGet150SkillTask()

	WriteLog(date("%H%M%S")..": Tài khoản:"..GetAccount()..", nhân vật:"..GetName()..", Sử dụng: "..list[index][5].."Đã học được: "..list[index][6]);
	Msg2Player("Đã học được kỹ năng "..list[index][6].."'. ")
	return 0

end

function main(sel)
	Genre, DetailType, Particular=GetItemProp(sel)
	return LearnSkillByBook(Particular, sbook_list);
end

--Mở nhiệm vụ nhận kỹ năng 150 - Modified By NgaVN - 20121207
if login_add then login_add(CheckIsCanGet150SkillTask, 2) end