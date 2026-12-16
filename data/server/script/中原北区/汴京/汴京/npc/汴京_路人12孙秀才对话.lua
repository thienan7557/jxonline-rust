--description: 中原北区 汴京府 路人12孙秀才对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
	UTask_tr = GetTask(4)
	if (UTask_tr == 60*256+20) then
		UTask_trsub60 = GetByte(GetTask(28),2)
		if (UTask_trsub60 == 0) then 
			DelItem(128)			--处理重接任务后，玩家捡起任务道具的情况
			AddNote("Tại cửa Bắc thành Biện Kinh, ngồi tán gẫu, đoán chữ với Tôn Tú Tài ")
			L60_sub2_Q1()
		elseif (UTask_trsub60 == 2) then
			L60_sub2_Q1()
		elseif (UTask_trsub60 == 3) then
			L60_sub2_Q2()
		elseif (UTask_trsub60 == 4) then 
			L60_sub2_Q3()
		elseif (UTask_trsub60 == 5) then 
			L60_sub2_Q4()
		elseif (UTask_trsub60 == 6) then 
			L60_sub2_Q5()
		elseif (UTask_trsub60 == 10) and (HaveItem(128) == 0) then		-- 道具丢失
			AddEventItem(128)
			Talk(1,"","Tại hạ rất bái phục sự thông minh của các hạ, xin hãy nhận thanh kiếm này, đừng từ chối! ")
		else
			Talk(1,"","Bái phục, bái phục!")
		end
	else
		i = random(0,3)
		if (i == 0) then
			Talk(1,"","Quốc phá sơn hà tại, thành xuân thảo mộc thâm. Cảm thời hoa tiễn lệ, tình biệt điểu kinh tâm. Ôi thật đáng thương!         ")
		elseif (i == 1) then
			Talk(1,"","Yến long hàn thủy nguyệt long sa; Dạ bạc tấu chuẩn cận tửu gia; Thương nữ bất tri vong quốc hận; Cách giang ưu xướng hậu đình hoa. ấy! Thật đáng thương! Đáng thương! ")
		elseif (i == 2) then
			Talk(1,"","Tần Thời Minh Nguyệt Hán Thời Quan, Vạn Lý Trường Chinh Nhân Vị Hoàn. Đảm Sứ Long Thành Phi Tướng Tại, Bất Giáo Hồ Mã Độ Âm Sơn!Chao ôi! Thật đáng thương! ")
		else
			Talk(1,"","Yến liễu họa kiều, phong liên thúy mộ, tham sai thập vạn nhân gia, trọng hồ điệp điệp thanh giai, hữu tam thu quế tử, tập lý hà hoaChao ôi! Đáng hận! Đáng hận!....Nếu như không phải là vì bài thơ này thì có lẽ Kim quốc cũng đã không khởi bin")
		end
	end
end

function L60_sub2_Q1()
	Say("Tiểu sinh có mấy chữ này. Trong một lúc bối rối chưa thể đoán ra, không biết người có thể đoán được không. 'Sàng tiền minh nguyệt quang'là chữ gì? ", 3, "Hoảng /no1", "Khoáng /L60_sub2_Q2", "Đảm /no1")
end;

function no1()
	SetTask(28, SetByte(GetTask(28),2,2))
	Talk(1,"","Chữ thứ nhất ngươi đóan chưa ra à?")
end;

function L60_sub2_Q2()
	Say("ừm! Còn chữ thứ hai: 'Hữu cước khoái như phong, điểm hỏa hữu thanh âm, gia thủy trà thiết thành, trường thảo hoa tương phóng'là chữ gì vậy? ", 3, "Thương /no2", "Luân /no2", "Bao /L60_sub2_Q3")
end;

function no2()
	SetTask(28, SetByte(GetTask(28),2,3))
	Talk(1,"","Phi dã phi dã! ")
end;

function L60_sub2_Q3()
	Say("Được rồi! Còn chữ thứ 3: 'Bất chính chỉ vi vãn tiết khuất' là chữ gì vậy?", 3, "cái /L60_sub2_Q4", "Oai /no3", "Thất /no3")
end;

function no3()
	SetTask(28, SetByte(GetTask(28),2,4))
	Talk(1,"","Ta thấy không phải vậy!")
end;

function L60_sub2_Q4()
	Say("Thế chữ thứ 4: 'Điểm điểm huỳnh hỏa chiếu giang biên' là chữ gì vậy?", 3, "Trọc /no4", "đạm /L60_sub2_Q5", "Nãng /no4")
end;

function no4()
	SetTask(28, SetByte(GetTask(28),2,5))
	Talk(1,"","Hình như không đúng phải không?")
end;

function L60_sub2_Q5()
	Say("Chữ cuối mới là khó đoán nhất! 'Đình tiền nguyệt đối ánh, ảnh hạ nhạn trận nhất hàng'", 3, "Liệu /L60_sub2_prise", "Liệu /no5", "Ưng /no5")
end;

function no5()
	SetTask(28, SetByte(GetTask(28),2,6))
	Talk(1,"","Chao ôi! Cuối cùng cũng chẳng xong! ")
end;

function L60_sub2_prise()
	Talk(1,"","Bội phục! Tiểu sinh rất vui được kết bạn với người, Tổ phụ của tiểu sinh vốn là nhà võ, đến đời tiểu sinh thì bỏ võ theo văn. Nhưng chỉ là một thư sinh vô dụng thôi. Tổ phụ của tiểu sinh có truyền lại cây đoản kiếm này, nhưng mà đối với tiểu s")
	AddEventItem(128)
	SetTask(28, SetByte(GetTask(28),2,10))
	AddNote("Đoán đúng tất cả những câu đố của tôn tú tài, được tặng cho cây đao Đoản Thủy ")
	Msg2Player("Nhận được cây đao Đoản Thủy ")
end;
