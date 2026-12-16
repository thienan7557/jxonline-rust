-- 昆仑 弟子 朱缺 30级任务
-- by：Dan_Deng(2003-07-30)

Include("\\script\\global\\skills_table.lua")

function main()
	UTask_kl = GetTask(9);
	if (GetSeries() == 4) and (GetFaction() == "昆仑派") then
		if (UTask_kl == 30*256+10) and (GetItemCount(111) >= 3) then		--30级任务完成
			L30_prise()
		elseif ((UTask_kl == 30*256) and (GetLevel() >= 30)) then		--30级任务启动
			Say("Sư tôn Chưởng môn có lệnh đi tìm 3 viên Dạ Minh Châu, những chuyện nhỏ nhặt như vậy thì giao cho ngươi đi làm vậy. ",2,"Dạ......... /L30_get_yes","Khả năng của ta thấp kém, chỉ sợ không đảm đương nổi. /L30_get_no")
		else
			Talk(1,"","Ta suy nghĩ mãi cũng không hiểu tại sao sư phụ ta vẫn còn để những người như lão già Thán tồn tại trên đời. Người ta thường nói không độc bất trượng phu, không giết lão đó đi cứ như là còn cái ung bọc... Ê, ngươi ở đây nghe lén gì đó! ")
		end
	else
		Talk(1,"","Côn Lôn phái nếu muốn cùng các môn phái ở trung nguyên bình đẳng địa vị, nhất định phải có những người võ công xuất chúng, nhân nghĩa hơn người như ta nắm quyền mới được!")
	end
end;

function L30_get_yes()
	Talk(1,"","Nghe nói gần đây có cái động Tuyết Báo, bên trong có rất nhiều dạ minh châu giá trị nổi tiếng khắp nơi, ta sẽ đi đến đây thử vận may vậy!")
	SetTask(9,30*256+10)
	AddNote("Tiếp nhận nhiệm vụ cấp 30: Vào Tuyết Báo động lấy về 3 viên Dạ Minh Châu ")
	Msg2Player("Tiếp nhận nhiệm vụ cấp 30: Vào Tuyết Báo động lấy về 3 viên Dạ Minh Châu ")
end;

function L30_get_no()
	Talk(1,"","Sư huynh sai bảo mà cũng dám không tuân lệnh, quả là to gan!")
end;

function L30_prise()
	Talk(1,"","Uhmm! Động tác cũng không đến nỗi chậm. Được! Ta sẽ phong ngươi là Thái Vi Hộ Pháp, từ đây về sau cứ cố gắng làm việc cho ta thì tất nhiên sẽ không ít lợi ích cho ngươi!")
	i = GetItemCount(111)
	for j = 1, i do DelItem(111) end
	SetTask(9,40*256)
	SetRank(22)
--	AddMagic(178)
--	AddMagic(172)
--	AddMagic(393)
--	AddMagic(173)
--	AddMagic(177)			-- 百川纳海
	add_kl(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Chúng mừng ngươi! Đã được thăng cấp thành Côn Lôn phái Thái Vi Hộ Pháp, học được võ công Nhất Khi Tam thanh, Thiên Tế Tấn Lôi, Thiên Thanh Địa Trọc, Bắc Minh Đáo Hải ")
	AddNote("Tìm được 3 hạt Dạ Minh Châu, hoàn thành nhiệm vụ cấp 30 của Côn Lôn, được thăng tiến trở Thái Vi Hộ Pháp ")
end;
