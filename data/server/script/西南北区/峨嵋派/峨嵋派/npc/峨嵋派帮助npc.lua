--峨嵋派帮助NPC

Include("\\script\\global\\map_helper.lua")
-- T2-sects: cắt Include dragonfive (hệ nhiệm vụ giáo dục tân thủ chưa cài), bỏ option Long Ngũ
npc_name = "Tuệ Ni"

function main(sel)

UTask_em = GetTask(1)

if (UTask_em < 10*256) then						--未接峨嵋派入门任务，未入峨嵋派
	if (GetFaction() ~= "") then				--如果玩家已经属于另一门派
		Say("Thí chủ có gì chỉ giáo chăng?", 3, "Tìm hiểu quý phái/org", "Tìm hiểu các vị nữ hiệp/member", "Tìm hiểu bố cục nơi này/config")
		return
	else
		Say("Thí chủ muốn gia nhập môn phái hay có gì cần giúp đỡ?", 4, "Tìm hiểu quý phái/org", "Tìm hiểu các vị nữ hiệp/member", "Tìm hiểu bố cục nơi này/config", "Làm sao để nhập môn?/task1")
		return	
	end
end;
	
if (UTask_em == 70*256) then					--峨嵋派已经出师		
	Say("Thì ra là tỷ muội đồng môn! Không biết có gì chỉ giáo!", 5, "Tìm hiểu lại Nga My Phái/org", "Tìm hiểu lại đồng môn trước kia/member", "Tìm hiểu lại bố cục nơi này/config", "Còn nhiệm vụ nào để làm nữa/task3","Tìm hiểu sở trường luyện công/map_help")
	return
end;	

Say("Sư muội có gì muốn hỏi?",5,"Tìm hiểu bổn phái/org", "Tìm hiểu đồng môn/member", "Tìm hiểu bố cục nơi này/config", "Tìm hiểu nhiệm vụ /task3","Tìm hiểu sở trường luyện công/map_help")

end;

----------------------------------------------------------------------------------------------

function org()
Say("Muốn tìm hiểu phương diện nào?", 4, "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;


function member()
Say("Muốn tìm hiểu ai?", 13, "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;


function config()
Say("Muốn tìm hiểu phương diện nào?", 4, "Các vùng lân cận/c1", "Trước núi/c2", "Kiến trúc chính/c3", "Sau núi/c4")
end;


function task1()
Say("Bổn phái chỉ thu nhận đệ tử nữ. Muốn nhập môn học nghệ, cần thông qua nhiệm vụ nhập môn.", 1, "Tìm hiểu cụ thể nhiệm vụ nhập môn/v1")
end;


function task2()
Say(": Ngươi đã xuất sư, không cần làm nhiệm vụ của bổn phái, hiện đã"..UTask_em..".", 0)
end;


function task3()

UTask_em = GetTask(1)

if (UTask_em < 10*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ nhập môn/v1")
end;

if (UTask_em == 10*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", giờ đã nhập môn, tiếp theo có thể tiến hành:", 1, "Nhiệm vụ gương đồng/v2")
end;

if (UTask_em > 10*256) and (UTask_em < 20*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ gương đồng/v2")
end;

if (UTask_em == 20*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ thu phục mãnh hổ /v3")
end;

if (UTask_em > 20*256) and (UTask_em < 30*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ thu phục mãnh hổ /v3")
end;

if (UTask_em == 30*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Hỏa Hồ /v4")
end;

if (UTask_em > 30*256) and (UTask_em < 40*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Hỏa Hồ /v4")
end;

if (UTask_em == 40*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Khúc phổ /v5")
end;

if (UTask_em > 40*256) and (UTask_em < 50*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Khúc phổ /v5")
end;

if (UTask_em == 50*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Tín Tướng Tự /v6")
end;

if (UTask_em > 50*256) and (UTask_em < 60*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Tín Tướng Tự /v6")
end;

if (UTask_em == 60*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_em > 60*256) and (UTask_em < 70*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_em >= 70*256) and (UTask_em < 80*256) then	
Say(" Muốn nhập môn học nghệ,trước tiên phải thông qua hoàn thành Nhiệm vụ nhập môn. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu.Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư. Hiện"..UTask_em..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ xuất sư /v8")
end;

end;

----------------------------------------------------------------------------------------------

function o1()
Say(" Nga Mi là môn phái do nữ nhi sáng lập.'Nga Mi' vừa là tên gọi của vị sư tổ sáng lập môn phái vừa là thánh địa núi Nga Mi ", 4, "Biết rồi/ok", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o2()
Say("Nga Mi sơn thuộc vùng Tây Nam, thế núi quanh co uốn lượn, trùng trùng điệp điệp", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o3()
Say("cùng với  Thiếu Lâm và Võ Đang hợp thành 3 danh môn chánh phái lớn ở Trung Nguyên. Các môn phái trong thiên hạ do nữ nhi sáng lập thì bổn môn đứng đầu", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Đặc sắc môn phái/o4")
end;

function o4()
Say("Nga Mi phái quy luật nghiêm khắc. Các đệ tử đều phải giữ mình trong sạch. Không những võ nghệ cao cường mà cầm kì thi họa cũng tinh thông", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3")
end;

--------------------------------

function m1()
Say("Vị trí: <color=blue>Chính điện<color>  Tọa độ: <color=blue>199,200<color>  phụ trách <color=blue>nhiệm vụ<color><enter>Trầm mặc ít nói nhưng rất khoan dung độ lượng. Quyết tâm phát dương quang đại Nga Mi phái.Vì nhiệm vụ sẵn sàngthể hy sinh cả bản thân", 13, "Biết rồi/ok", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m2()
Say("Vị trí: <color=blue>Thanh Âm đình<color>  Tọa độ: <color=blue>239,332<color>  phụ trách <color=blue>nhiệm vụ<color><enter>tinh thông trà đạo nhưng tính cách kiêu căng. Biết bao trang nam tử đã đổ lệ vì cô ta", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m3()
Say("Vị trí: <color=blue>Nghênh Khách Thạch<color>  Tọa độ: <color=blue>227,322<color>  phụ trách <color=blue>nhiệm vụ<color><enter>tinh thông âm luật, thông minh lanh lợi, sống nội tâm", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m4()
Say("Vị trí: <color=blue>Bán Sơn Phá<color>  Tọa độ: <color=blue>229,320<color>  phụ trách <color=blue>nhiệm vụ<color><enter> bên ngoài đa sầu đa cảm nhưng bên trong cứng rắn đôi khicố chấp. Một khi đã quyết định chuyện gì thì khó ai ngăn cản được", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m5()
Say("Vị trí: <color=blue>Toàn Thiên Phá<color>  Tọa độ: <color=blue>221,321<color>  phụ trách <color=blue>nhiệm vụ<color><enter> là người hoạt bát vui vẻ, nhân hậu đáng yêu!", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m6()
Say("Vị trí: <color=blue>Hậu đường<color>  Tọa độ: <color=blue>242,305<color>  phụ trách <color=blue>nhiệm vụ<color><enter> thân thiện dễ gần, yêu thương súc vật, đôi lúc rất nhu nhược", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m7()
Say("Vị trí: <color=blue>Tả Biên điện<color>  Tọa độ: <color=blue>201,199<color>  phụ trách <color=blue>nhiệm vụ<color><enter>tính tình phóng khoáng, hành xử thận trọng, rất yêu quý  Tần ỷ Phong", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m8()
Say("Vị trí: <color=blue>Toàn Thiên Phá<color>  Tọa độ: <color=blue>231,313<color>  phụ trách <color=blue>nhiệm vụ<color><enter> là người sống nội tâm, trầm tĩnh ít nói!", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m9()
Say("Vị trí: <color=blue>Tiền điện<color>  Tọa độ: <color=blue>200,198<color>  phụ trách <color=blue>nhiệm vụ<color><enter> là người nhu nhược, luôn lưỡng lự giữa hồng trần và cõi phật. Nhiều lúc tự làm khổ mình và khổ cả người khác!", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m10()
Say("Vị trí: <color=blue>Giảng Kinh đường <color>  Tọa độ: <color=blue>197,200<color>  phụ trách <color=blue>nhiệm vụ<color><enter> là người quyết đoán, yêu ghét rõ ràng", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m11()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>247,305<color>  phụ trách <color=blue>Giao dịch binh khí<color>", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Tâm/m12", "Ni Cô Diệu Khiết/m13")
end;

function m12()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>246,307<color>  phụ trách <color=blue>Giao dịch trang bị<color>", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Khiết/m13")
end;

function m13()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>244,306<color>  phụ trách <color=blue>Giao dịch dược phẩm<color>", 13, "Biết rồi/ok", "Chưởng môn Thanh Hiểu Sư Thái/m1", "Chiết Mai Tiên Tử Diệp Băng Ngân/m2", "Phất Vân Tiên Tử Tần ỷ Phong/m3", "Hoành Ba Tiên Tử Hà Linh Phiêu/m4", "Di Quang Tiên Tử Tạ Vân La/m5", "ánh Tuyết Tiên Tử Mục Vân Từ /m6", "Bái Nguyệt Tiên Tử Tô Từ Hinh/m7", "Ni Cô Diệu Trần/m8", "Ni Cô Diệu ẩn/m9", "Ni Cô Diệu Như /m10", "Ni Cô Diệu Linh/m11", "Ni Cô Diệu Tâm/m12")
end;

--------------------------------

function c1()
Say("Dưới chân núi có 2 hướng đi. Đông  đi Thành Đô, Nam đi Trường Giang Nguyên đầu.", 4, "Biết rồi/ok", "Trước núi/c2", "Kiến trúc chính/c3", "Sau núi/c4")
end;

function c2()
Say("Trên núi gồm có: Thanh Âm đình (239,331) , Toàn Thiên Phá (221,321) , Nghênh Khách Thạch (227,322) , Bán Sơn Phá (229,320) ", 4, "Biết rồi/ok", "Các vùng lân cận/c1", "Kiến trúc chính/c3", "Sau núi/c4")
end;

function c3()
Say("trước núi có Tiền điện (237,311) , Giảng Kinh đường (240,308) , Chính điện (248,304) , Tả Biên điện (246,304) ", 4, "Biết rồi/ok", "Các vùng lân cận/c1", "Trước núi/c2", "Sau núi/c4")
end;

function c4()
Say("Sau núi có Mãnh Hổ động (281,297) và Ngạc Ngư hồ (303,308) .", 4, "Biết rồi/ok", "Các vùng lân cận/c1", "Trước núi/c2", "Kiến trúc chính/c3")
end;

--------------------------------

function v1()							
Talk(6, "", "Thông qua hoàn thành nhiệm vụ này, có thể gia nhập Nga Mi phái, trở thành <color=blue>Bố Y Ni<color>, học được võ công <color=blue>Phiêu Tuyết Xuyên Vân<color>.<enter>Tiếp nhận nhiệm vụ, cần phải đạt điều kiện sau: Ngũ hành thuộc tính: hệ Thủy, đẳng cấp đạt đến 10, không làm nhiệm vụ nhập môn của bất kỳ môn phái nào","Bước 1: Đến <color=blue>Thanh Âm đình<color> gặp <color=blue>Diệp Băng Hân<color>, tiếp nhận nhiệm vụ, qua 'Trà quan'", "Bước 2: Đến <color=blue>Nghênh Khách Thạch<color> gặp <color=blue>Tần ỷ Phong <color>, qua 'Cầm quan'", "Bước 3: Đến <color=blue>Bán Sơn Phá<color> gặp <color=blue>Hà Linh Phiêu<color>, qua 'Văn quan'", "Bước 4: Đến <color=blue>Toàn Thiên Phá<color> gặp <color=blue>Tạ Vân Lâu <color>,xông Toàn Thiên Phá, đánh bại <color=blue>Vũ Y Ni<color>, lấy được <color=red>Bạch Ngọc Như ý<color>.", "Bước 5: Về <color=blue>Chính điện<color> giao <color=red>Bạch Ngọc Như ý<color> cho <color=blue>Chưởng môn Thanh Hiểu Sư Thái<color>, hoàn thành nhiệm vụ.")
end;


function v2()
Talk(9, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Vũ Y Ni<color>, học được võ công <color=blue>Nga Mi Kiếm pháp,Nga Mi Chưởng pháp,Thu Phong Diệp<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 10","Bước 1: Đến <color=blue>Tiền điện<color> gặp <color=blue>Ni Cô Diệu ẩn<color>, tiếp nhận nhiệm vụ,  đi lấy <color=red>nửa mảnh gương trái<color>.", "Bước 2: Đến <color=blue>Dưới núi<color> tìm <color=blue>Diệu ẩn tướng công (240,328)<color>, lấy được <color=red>nửa mảnh gương phải<color>.", "Bước 3: Đến <color=blue>Thành Đô<color> tìm <color=blue>thợ rèn <color>, tiếp nhận nhiệm vụ đi tìm <color=red>Lượng Ngân Khoáng<color>.", "Bước 4: Ra <color=blue>cổng phía tây Thành Đô<color> để tìm <color=red>Lượng Ngân Khoáng<color>.", "Bước 5: giao Lượng Ngân Khoáng cho <color=blue>thợ rèn <color>, nhận được <color=red>tấm gương hoàn chỉnh<color>.", "Bước 6: Trở về <color=blue>Tiền điện<color>,đối thoại với <color=blue>Diệu ẩn<color>, sau đó mang <color=red>gương đồng<color> cho <color=blue>Diệu ẩn tướng công<color>. Nếu gương đồng bị mất, phải thực hiện nhiệm vụ lại từ đầu.", "Bước 7: Lại xuống <color=blue>chân núi<color>, giao <color=red>gương đồng<color> cho <color=blue>Diệu ẩn tướng công<color>.", "Bước 8: Trở về <color=blue>Tiền điện<color>, gặp <color=blue>Ni Cô Diệu ẩn<color>, hoàn thành nhiệm vụ.")
end;


function v3()
Talk(4, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Cẩm Y Ni<color>, học được võ công <color=blue>Tứ Tượng Đồng Quy,Vọng Nguyệt,Phong Vũ Phiêu Hương<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 20 và đã hoàn thành nhiệm vụ gương đồng.","Bước 1: Đến <color=blue>Giảng Kinh đường <color> gặp <color=blue>Ni Cô Diệu Như<color>, tiếp nhận nhiệm vụ, đến <color=blue>Mãnh Hổ động<color> thu phục mãnh hổ ", "Bước 2: Đến <color=blue>Mãnh Hổ động<color>,liên tục đánh bại <color=blue>Bạch hổ tinh (221,202)<color> 3 lần", "Bước 3: Trở về <color=blue>Giảng Kinh đường <color>, báo tin cho <color=blue>Ni Cô Diệu Như<color>, hoàn thành nhiệm vụ.")
end;


function v4()
Talk(5, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Bạch Liên Tiên tử<color>, học được võ công <color=blue>Nhất Diệp Tri Thu, Lưu Thủy, Băng Tâm Quyết<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 30 và đã hoàn thành nhiệm vụ thu phục mãnh hổ ","Bước 1: Đến <color=blue>hậu Đường <color> gặp <color=blue>Mục Vân Từ<color>, tiếp nhận nhiệm vụ, đến <color=blue>Ngạc Ngư hồ<color> tìm <color=red>Hỏa hồ<color>.", "Bước 2: Trước khi đi tìm Hỏa hồ, cần đến <color=blue>Thành Đô<color> mua <color=red> đùi gà<color>.", "Bước 3: Đến <color=blue>Ngạc Ngư hồ<color> đánh bại <color=blue>Thằn lằn chúa<color>, tìm được <color=red>Hỏa hồ<color>.", "Bước 4: Trở về <color=blue>hậu Đường<color>, giao <color=red>Hỏa hồ<color> cho <color=blue>Mục Vân Từ<color>, hoàn thành nhiệm vụ. Nếu Hỏa hồ bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;


function v5()
Talk(8, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Thanh Liên Tiên tử<color>, học được võ công <color=blue>Bất Diệt Bất Tuyệt, Mộng Điệp<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 40 và đã hoàn thành nhiệm vụ Hỏa hồ ","Bước 1: Đến <color=blue>Tả Biên điện<color> gặp <color=blue>Tô Từ Hinh<color>, tiếp nhận nhiệm vụ, đi tìm <color=red>khúc phổ 'Bách Điểu Triều Phụng'<color>.", "Bước 2: Đến <color=blue>Thần Tiên động<color> tìm <color=blue>Cao nhân (234,204)<color>, trước tiên đánh bại <color=blue>Linh thú<color>, sau đó nhận nhiệm vụ đi tìm <color=red>'Phù Dung Cẩm Kê đồ'<color>.", "Bước 3: Trở về <color=blue>Thành Đô tìm Thái Bình Tiêu Cục<color>, gặp <color=blue>chủ Tiêu cục (377,316)<color>, tiếp nhận nhiệm vụ, đi tìm <color=red>Linh Xạ Hương Nang, Ưng Tình Hộ Thân phù<color> và <color=red>Bích Tỷ Giới Chỉ<color>.", "Bước 4: đi tìm <color=blue>Tiết Tiểu Muội (383,315)<color> để lấy <color=red>Linh Xạ Hương Nang<color>?đến  Tín Tướng tự tìm <color=blue>Từ Vân Pháp sư (402,319)<color> để lấy <color=red>Ưng Tình Hộ Thân phù<color>?tìm <color=blue>Tân Viên ngoại (400,309)<color> để lấy <color=red>Bích Tỷ Giới Chỉ<color>.", "Bước 5: Trở về gặp <color=blue>Chủ Tiêu Cục<color>, giao <color=blue>3 thứ ông ta cần<color>, lấy được <color=red>'Phù Dung Cẩm Kê đồ'<color>.", "Bước 6: Trở lại <color=blue>Thần Tiên động<color>, giao 'Phù Dung Cẩm Kê đồ' cho <color=blue>Cao nhân<color> đổi lấy <color=red>'Bách Điểu Triều Phụng'<color>.", "Bước 7: Trở về <color=blue>Tả Biên điện<color>, giao <color=red>'Bách Điểu Triều Phụng'<color> cho <color=blue>Tô Từ Hinh<color>, hoàn thành nhiệm vụ. Nếu 'Bách Điểu Triều Phụng' bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;


function v6()
Talk(5, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Tán Hoa Thiên Nữ<color>, học được võ công <color=blue>Phật Quang Phổ Chiếu, Từ Hàng Phổ Độ<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 50 và đã hoàn thành nhiệm vụ Khúc phổ ","Bước 1: Đến <color=blue>Chính điện<color> gặp <color=blue>Chưởng môn Thanh Hiểu Sư Thái<color>, tiếp nhận nhiệm vụ, giao <color=red>'Kim Tuyến Tú Tượng Kim Cang Kinh'<color> đến <color=blue>Tín Tướng tự<color>.", "Bước 2: Đến <color=blue>Tín Tướng tự<color>, gặp <color=blue>Từ Vân Pháp sư<color>,biết được phương trượng Từ Hải đại sư đã đến <color=blue> địa đạo hậu viện<color>.", "Bước 3: Đi vào <color=blue> địa đạo hậu viện<color>, đánh bại <color=blue>Phản tăng đầu mục<color>, cứu được Từ Hải đại sư, giao <color=red>'Kim Tuyến Tú Tượng Kim Cang Kinh'<color>.Nếu 'Kim Tuyến Tú Tượng Kim Cang Kinh' bị mất, phải thực hiện nhiệm vụ lại từ đầu.", "Bước 4: Trở về <color=blue>Chính điện<color>, gặp <color=blue>Chưởng môn<color> phục mệnh, hoàn thành nhiệm vụ.")
end;


function v7()
Talk(4, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Thánh Nữ<color>, thuận lợi xuất sư.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 50 và đã hoàn thành nhiệm vụ Tín Tướng tự ","Bước 1: Đến <color=blue>Chính điện<color> gặp <color=blue>Chưởng môn Thanh Hiểu Sư Thái<color>, tiếp nhận nhiệm vụ, đoạt lại tín vật <color=red>Yên Ngọc Chỉ hoàn<color>.", "Bước 2: Đến <color=blue>Trường Giang nguyên đầu<color> đánh bại phản đồ <color=blue>Thanh Hòa<color>, lấy được <color=red>Yên Ngọc Chỉ hoàn<color>.", "Bước 3: Trở về <color=blue>Chính điện<color>, giao <color=red>Yên Ngọc Chỉ hoàn<color> cho <color=blue>Chưởng môn<color>, hoàn thành nhiệm vụ. Nếu Yên Ngọc Chỉ hoàn bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;

function v8()
Talk(3,"","Thông qua nhiệm vụ trùng phản sư môn, ngươi được phong là<color=blue> Kim Đỉnh Thánh Nữ<color>, học được tuyệt học trấn phái<color=blue> Bất Diệt Bất Tuyệt, Phật Quang Phổ Chiếu, Thanh Âm Phạn Xướng<color>.","Bước 1: Sau khi đẳng cấp của bạn vượt qua cấp 60 tại<color=blue> Chánh điện <color>gặp <color=blue>Chưởng môn Thanh Hiểu Sư Thái<color>, thỉnh cầu trùng phản Nga My Phái.","Bước 2: Thông qua giao nộp <color=red>50000 lượng<color>, trùng phản Nga My Phái.")
end;

--------------------------------

function ok()
end;
