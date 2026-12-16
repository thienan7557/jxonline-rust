--description: 天忍教风堂堂主完颜雪衣
--author: yuanlan	
--date: 2003/5/19
--Dan_Deng(2003-07-22), 加入门派任务的等级要求
-- Update: Dan_Deng(2003-08-14)
-- Update: xiaoyang(2004\4\12) 加入90级门派任务

Include("\\script\\global\\skills_table.lua")

Include("\\script\\item\\skillbook.lua")

function main()
	UTask_tr = GetTask(4);
	Uworld127 = GetTask(127)
	if(GetSeries() == 3) and (GetFaction() == "天忍教") then
		if(UTask_tr == 30*256) and (GetLevel() >= 30) then
			Say("Chỉ vài ngày nữa là sinh nhật Mẹ ta - Hoàng hậu nước Đại Kim, bổn Đường chủ dự định tặng Mẫu hậu một chiếc áo ngọc, nhưng còn thiếu bốn loại đá quý: <color=Red>Cáp Huyết Hồng, Băng Tinh Lam, Tổ Mẫu Lục, Vân Mộng Tử<color>. Ta nghe nói ở <color=Red>Tần Lăng<color> có rất nhiều ngọc quý, ngươi có muốn giúp ta đi tìm không?", 2, "Vinh hạnh làm việc cho công chúa /L30_get_yes", "Thuộc hạ vẫn còn một chuyện khác. /L30_get_no")
		elseif(UTask_tr == 30*256+20) and (HaveItem(59) == 1) and (HaveItem(60) == 1) and (HaveItem(61) == 1) and (HaveItem(62) == 1) then
			L30_prise()
		elseif(UTask_tr > 30*256) and (UTask_tr < 40*256) then					--已经接到30级任务，尚未完成
			Talk(1,"","Ngươi có thể nhờ <color=Red>Ô Đàn Chủ<color> đưa đến <color=Red>Tần Lăng<color>, hãy nhớ bốn loại đá quý mà ta cần <color=Red>Cáp Huyết Hồng<color>, <color=Red>Băng Tinh Lam<color>, <color=Red>Tổ Mẫu Lục<color>, <color=Red>Vân Mộng Tử<color>.")
		else					--已经完成30级任务，尚未出师（缺省对话）
			Talk(1,"","Phụ vương cần ta giúp người thu phục Võ lâm Trung Nguyên, nếu Thiên Nhẫn giáo không được sự ủng hộ từ Phụ vương ta, thì không thể phát triển như thế này.")
		end
	elseif(Uworld127 == 10) and (HaveItem(374) == 1) then
		Talk(15,"Uworld127_killer","Cung kính Thất công chúa điện hạ.","Người kia từ đâu đến, tại sao đến đây? Ngươi muốn chết sao?","Tại hạ không dám đem tính mạng mình ra đùa.","A! Ngươi to gan thật. Người đâu! Kéo hắn ra cho chó ăn.","Nghe nói công chúa đang tìm kiếm một con đại điêu?","ừm….Ngươi biết ở đâu có sao?","Tuy tại hạ không biết, nhưng chỉ cần ngài đáp ứng một điều kiện, ta sẽ có ngay con đó!","ừm….Lại một tên chỉ biết nói suông.","Binh mã Đại Kim hùng hậu, sao không sợ chết được? Làm sao ta dám lừa Thất công chúa?","…..Ngươi cần điều kiện gì?","Cho đến lúc ta quay lại, không được giết người nào trong phủ.","Thật buồn cuời, nếu một năm sau ngươi vẫn chưa quay lại thì sao?","Đảm bảo ta sẽ quay lại trong một tháng.","Được! Quân tử nhất ngôn. Sau một tháng nếu không gặp ngươi, bọn chúng sẽ chết hết!","Sẽ không có ngày đó đâu.")
	elseif(Uworld127 == 10) then
		Talk(1,"","Không có lệnh bài mà ngươi dám vào phủ công chúa ư? Quả là gan dạ. Tha cho ngươi không có ác ý, mau ra khỏi đây. Lần sau đừng có trách.")
	elseif(Uworld127 == 20) and (HaveItem(374) == 0) then
		Talk(1,"","Tên tiểu tử này, mau cút đi! Chạy cho nhanh nếu không ta cắt chân ngươi bây giờ!")
	elseif(Uworld127 == 30)and(HaveItem(369) == 1) then
		DelItem(369)
		Talk(6,"Uworld127_over","Tuyết Y công chúa, đây là con Đại điêu ngài cần.","Tốt tốt! Ngươi quả thật không tệ!","Nhưng vẫn có những người không biết gì đòi lấy đầu ta.","Đừng tính toán với bọn ấy làm gì, sau này ngươi chỉ cần theo ta là được.","Xin thứ lỗi, tại hạ lang thang giang hồ quen rồi. Không muốn theo ai cả.",".....Dám nói thế trước mặt ta, trước giờ chỉ có mình ngươi.")
	elseif(Uworld127 == 30) then
		Talk(1,"","con Đại điêu đâu? Lấy được rồi mau đưa ra chứ!")
	elseif(Uworld127 == 255) then
		if(GetSex() == 0) then
			Talk(1,"","Hảo tỷ tỷ, lần sau hãy đến chơi với Tuyết Y.")
		else
			Talk(1,"","Hảo huynh, lần sau hãy đến chơi với Tuyết Y.")
		end
	elseif(UTask_tr >= 70) then							--已经出师
		Talk(1,"","Ngươi thật là nhân tài hiếm có, hy vọng chúng ta sẽ là huynh đệ chứ không phải kẻ thù, có cơ hội ta sẽ tiến cử ngươi với Phụ vương, phục vụ cho Đại Kim ta, cho tên hoàng đế Nam triều kia phải đền mạng chứ?")
	else
		Talk(1,"","Giáo chủ Thiên Nhẫn giáo là quốc sư Đại Kim ta, Phụ vương rất quý trọng ông ta, vì thế cho ta gia nhập bổn giáo làm Đường chủ như bây giờ.")
	end
end;

function L30_get_yes()
	Talk(1,"","Phong Đường Đường chủ Tốt quá, nhưng nghe nói đường đến Tần Lăng rất nguy hiểm, nhiều người đi tìm châu báu phải bỏ mạng, ngươi có thể đến Biện Kinh đi xa phu, nhưng <color=Red>Ô Đàn Chủ<color> thông thạo khu vực Tây Bắc, ngươi có thể nhờ hắn đưa ngươi đi.")
	SetTask(4, 30*256+20)
	AddNote("Tại tầng hầm thứ 3 của Thiên Nhẫn giáo gặp Phong Đường Đường chủ Hoàn Nhan Tuyết Y (213, 201) , nhận <color=red>nhiệm vụ Bảo Thạch<color>. Đi Tần Lăng tìm 4 loại đá quý. ")
	Msg2Player("Tại tầng hầm thứ 3 của Thiên Nhẫn giáo gặp Phong Đường Đường chủ Hoàn Nhan Tuyết Y (213, 201) , nhận <color=red>nhiệm vụ Bảo Thạch<color>. Đi Tần Lăng tìm 4 loại đá quý. ")
end;

function L30_get_no()
	Talk(1,"","..........… ")
end;

function L30_prise()
	Talk(1,"","Ngươi thật tài, loại đá quý thế này mà cũng tìm được! Mẫu hậu hẳn sẽ rất thích chiếc áo ngọc!")
	SetRank(58)
	DelItem(59)
	DelItem(60)
	DelItem(61)
	DelItem(62)
	SetTask(4, 40*256)
--	AddMagic(141)
--	AddMagic(138)
--	AddMagic(140)
	add_tr(40)			-- 调用skills_table.lua中的函数，参数为学到多少级技能。
	Msg2Player("Đưa bốn loại đá quý cho Phong Đường Đường chủ Hoàn Nhan Tuyết Y, hoàn thành nhiệm vụ Bảo Thạch. Được phong: U Minh Tử Sĩ. Học được võ công: Liệt Hỏa Tình Thiên, Thôi sơn Điền Hải, Phi Hồng Vô Tích. ")
	AddNote("Quay lại Thiên Nhẫn giáo, đưa bốn loại đá quý cho Phong Đường Đường chủ Hoàn Nhan Tuyết Y, hoàn thành nhiệm vụ Bảo Thạch. Trở thành U Minh Tử Sĩ. ")
end;

function Uworld127_killer()
	DelItem(374)
	SetTask(127,20)
	AddNote("Nhận nhiệm vụ: Đến Kiếm các bắt Đại điêu ")
	Msg2Player("Nhận nhiệm vụ: Đến Kiếm các bắt Đại điêu ")
end

function Uworld127_over()
	if (GetTask(4) >= 70*256) and (GetTask(4) ~= 75*256) then		-- 是天忍出师弟子
		Talk(2,"","Hòm sách mật của Thiên Nhẫn ta giao cho ngươi, nếu từ chối ta sẽ giết ngươi, quyết không nuốt lời.","Đã như vậy, tại hạ không thể không nhận lời.")
		if (HaveMagic(361) == -1) then		-- 必须没有技能的才给技能
      	AddMagic(361,1)
		end
		if (HaveMagic(362) == -1) then		-- 必须没有技能的才给技能
   	   AddMagic(362,1)
		end
		if (HaveMagic(391) == -1) then		-- 必须没有技能的才给技能
	      AddMagic(391)
		end
		CheckIsCanGet150SkillTask()
		Msg2Player("Đưa Đại điêu cho Hoàn Nhan Tuyết Y, học được kỹ năng Vân Long Kích, Thiên Ngoại Lưu Tinh, Nhiếp Hồn Loạn Tâm. Quay lại báo tin cho Lưu lão gia. ")
		SetTask(127,110)
	else
		Talk(1,"","Được!lần sau nhớ đến thăm Tuyết Y!")
		SetTask(127,100)
		Msg2Player("Đưa Đại điêu cho Hoàn Nhan Tuyết Y, quay lại báo tin cho Lưu lão gia ")
	end
end
